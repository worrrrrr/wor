//! Read-only built-in tools and the registry the model sees.
//!
//! Everything here is deliberately side-effect free: files are only read,
//! directories are only listed, and `now` only reports the clock. Paths are
//! resolved through canonicalization and must stay inside the root the set was
//! built with, so `..` and symlinks cannot escape it.
//!
//! The built-ins do their small filesystem work synchronously inside the
//! returned future. That is acceptable for reads capped at [`MAX_READ_BYTES`]
//! and listings capped at [`MAX_LIST_ENTRIES`]; move them to a blocking pool
//! before any tool performs slow I/O.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::AgentError;
use crate::chat::{BoxFuture, ToolSpec};

/// Default ceiling for `read_file`, in bytes.
pub const MAX_READ_BYTES: usize = 64 * 1024;
/// Default ceiling for `list_dir`, in entries.
pub const MAX_LIST_ENTRIES: usize = 200;

/// One capability the model may call.
///
/// `run` returns a boxed future so the trait stays object-safe and tools can
/// live in a [`ToolSet`] behind `dyn Tool`.
pub trait Tool: Send + Sync {
    /// Name the model uses in `tool_calls`.
    fn name(&self) -> &str;
    /// One-line description shown to the model.
    fn description(&self) -> &str;
    /// JSON Schema for the arguments object.
    fn parameters(&self) -> Value;
    /// Execute the tool. Errors are reported to the model, not panicked on.
    fn run<'a>(&'a self, args: Value) -> BoxFuture<'a, Result<String, AgentError>>;
}

/// Registered tools, in advertisement order.
#[derive(Default)]
pub struct ToolSet {
    tools: Vec<Box<dyn Tool>>,
}

impl ToolSet {
    /// An empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// The three read-only tools, confined to `root`.
    pub fn builtin(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let mut set = Self::new();
        set.register(ReadFileTool::new(root.clone()))
            .register(ListDirTool::new(root))
            .register(NowTool);
        set
    }

    /// Add a tool. Registering a name that already exists replaces the old
    /// tool, so the model is never offered duplicate names.
    pub fn register(&mut self, tool: impl Tool + 'static) -> &mut Self {
        self.tools.retain(|existing| existing.name() != tool.name());
        self.tools.push(Box::new(tool));
        self
    }

    /// Advertise every registered tool to the model.
    pub fn specs(&self) -> Vec<ToolSpec> {
        self.tools
            .iter()
            .map(|tool| ToolSpec {
                name: tool.name().to_owned(),
                description: tool.description().to_owned(),
                parameters: tool.parameters(),
            })
            .collect()
    }

    /// Look up one tool by name.
    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools
            .iter()
            .find(|tool| tool.name() == name)
            .map(AsRef::as_ref)
    }

    /// Names in advertisement order.
    pub fn names(&self) -> Vec<&str> {
        self.tools.iter().map(|tool| tool.name()).collect()
    }

    /// Run a tool by name.
    pub async fn run(&self, name: &str, args: Value) -> Result<String, AgentError> {
        let tool = self
            .get(name)
            .ok_or_else(|| AgentError::UnknownTool(name.to_owned()))?;
        tool.run(args).await
    }
}

/// Read a UTF-8 text file under a fixed root.
pub struct ReadFileTool {
    root: PathBuf,
    max_bytes: usize,
}

impl ReadFileTool {
    /// Confine reads to `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            max_bytes: MAX_READ_BYTES,
        }
    }

    /// Change the byte cap used when reading.
    pub fn with_max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    fn read(&self, args: &Value) -> Result<String, AgentError> {
        let path = string_arg(args, "path")?;
        let resolved = resolve_inside(&self.root, &path)?;
        let metadata = fs::metadata(&resolved)
            .map_err(|error| AgentError::Input(format!("{path}: {error}")))?;
        if !metadata.is_file() {
            return Err(AgentError::Input(format!("{path}: not a regular file")));
        }
        if metadata.len() > self.max_bytes as u64 {
            return Err(AgentError::Input(format!(
                "{path}: {} bytes exceeds the {} byte limit",
                metadata.len(),
                self.max_bytes
            )));
        }
        let bytes =
            fs::read(&resolved).map_err(|error| AgentError::Input(format!("{path}: {error}")))?;
        if bytes.len() > self.max_bytes {
            return Err(AgentError::Input(format!(
                "{path}: file grew past the {} byte limit while reading",
                self.max_bytes
            )));
        }
        String::from_utf8(bytes).map_err(|_| AgentError::Input(format!("{path}: not valid UTF-8")))
    }
}

impl Tool for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }

    fn description(&self) -> &str {
        "Read a UTF-8 text file inside the workspace root. Returns its contents."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path relative to the workspace root."
                }
            },
            "required": ["path"],
            "additionalProperties": false
        })
    }

    fn run<'a>(&'a self, args: Value) -> BoxFuture<'a, Result<String, AgentError>> {
        Box::pin(async move { self.read(&args) })
    }
}

/// List one directory under a fixed root.
pub struct ListDirTool {
    root: PathBuf,
}

impl ListDirTool {
    /// Confine listings to `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn list(&self, args: &Value) -> Result<String, AgentError> {
        let path = string_arg(args, "path")?;
        let resolved = resolve_inside(&self.root, &path)?;
        let mut entries = Vec::new();
        for entry in fs::read_dir(&resolved)
            .map_err(|error| AgentError::Input(format!("{path}: {error}")))?
        {
            let entry = entry.map_err(|error| AgentError::Input(format!("{path}: {error}")))?;
            let name = entry.file_name().to_string_lossy().to_string();
            let kind = entry
                .file_type()
                .map_err(|error| AgentError::Input(format!("{path}: {error}")))?;
            entries.push(if kind.is_dir() {
                format!("{name}/")
            } else {
                name
            });
            if entries.len() >= MAX_LIST_ENTRIES {
                entries.push(format!("…stopped after {MAX_LIST_ENTRIES} entries"));
                break;
            }
        }
        entries.sort();
        if entries.is_empty() {
            Ok(format!("{path}: empty directory"))
        } else {
            Ok(entries.join("\n"))
        }
    }
}

impl Tool for ListDirTool {
    fn name(&self) -> &str {
        "list_dir"
    }

    fn description(&self) -> &str {
        "List entries of a directory inside the workspace root. Directories end with `/`."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Directory relative to the workspace root; `.` for the root."
                }
            },
            "required": ["path"],
            "additionalProperties": false
        })
    }

    fn run<'a>(&'a self, args: Value) -> BoxFuture<'a, Result<String, AgentError>> {
        Box::pin(async move { self.list(&args) })
    }
}

/// Report the current UTC time.
pub struct NowTool;

impl Tool for NowTool {
    fn name(&self) -> &str {
        "now"
    }

    fn description(&self) -> &str {
        "Return the current UTC time as an ISO-8601 timestamp."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    fn run<'a>(&'a self, _args: Value) -> BoxFuture<'a, Result<String, AgentError>> {
        Box::pin(async move { Ok(format_iso8601(SystemTime::now())) })
    }
}

/// Format a `SystemTime` as `YYYY-MM-DDTHH:MM:SSZ`.
///
/// Avoids a date-library dependency; the conversion is the standard
/// civil-from-days algorithm applied to whole UTC days.
pub fn format_iso8601(time: SystemTime) -> String {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        (rest % 3600) / 60,
        rest % 60
    )
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = (z - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_prime + 2) / 5 + 1) as u32;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// Canonicalize `path` under `root` and reject anything that escapes it.
fn resolve_inside(root: &Path, path: &str) -> Result<PathBuf, AgentError> {
    let root = root
        .canonicalize()
        .map_err(|error| AgentError::Input(format!("root {}: {error}", root.display())))?;
    let candidate = root.join(path);
    let resolved = candidate
        .canonicalize()
        .map_err(|error| AgentError::Input(format!("{path}: {error}")))?;
    if !resolved.starts_with(&root) {
        return Err(AgentError::Input(format!(
            "path `{path}` is outside the allowed root {}",
            root.display()
        )));
    }
    Ok(resolved)
}

fn string_arg(args: &Value, key: &str) -> Result<String, AgentError> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| AgentError::Input(format!("`{key}` must be a string")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_root(label: &str) -> PathBuf {
        let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("wor-agent-{label}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn read_file_returns_contents_inside_the_root() {
        let root = temp_root("read-ok");
        fs::write(root.join("note.txt"), "hello").unwrap();
        let output =
            futures_block_on(ReadFileTool::new(&root).run(json!({"path": "note.txt"}))).unwrap();
        assert_eq!(output, "hello");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn read_file_rejects_a_path_outside_the_root() {
        let parent = temp_root("read-escape");
        let root = parent.join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(parent.join("secret.txt"), "secret").unwrap();

        let tool = ReadFileTool::new(&root);
        let error = futures_block_on(tool.run(json!({"path": "../secret.txt"}))).unwrap_err();
        assert!(
            error.to_string().contains("outside the allowed root"),
            "unexpected error: {error}"
        );
        // An absolute path is joined as-is by `Path::join`, so it must fail too.
        let absolute = parent.join("secret.txt");
        let error =
            futures_block_on(tool.run(json!({"path": absolute.to_string_lossy()}))).unwrap_err();
        assert!(error.to_string().contains("outside the allowed root"));
        let _ = fs::remove_dir_all(parent);
    }

    #[test]
    fn read_file_rejects_oversized_files() {
        let root = temp_root("read-big");
        fs::write(root.join("big.txt"), "0123456789").unwrap();
        let tool = ReadFileTool::new(&root).with_max_bytes(4);
        let error = futures_block_on(tool.run(json!({"path": "big.txt"}))).unwrap_err();
        assert!(error.to_string().contains("exceeds the 4 byte limit"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn read_file_rejects_non_utf8() {
        let root = temp_root("read-binary");
        fs::write(root.join("bin"), [0xff, 0xfe, 0x00]).unwrap();
        let error =
            futures_block_on(ReadFileTool::new(&root).run(json!({"path": "bin"}))).unwrap_err();
        assert!(error.to_string().contains("not valid UTF-8"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn list_dir_marks_directories_and_rejects_escapes() {
        let root = temp_root("list");
        fs::create_dir(root.join("sub")).unwrap();
        fs::write(root.join("a.txt"), "a").unwrap();
        let tool = ListDirTool::new(&root);
        let listing = futures_block_on(tool.run(json!({"path": "."}))).unwrap();
        assert_eq!(listing, "a.txt\nsub/");
        assert!(futures_block_on(tool.run(json!({"path": "../"}))).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn builtin_set_advertises_only_read_only_tools() {
        let root = temp_root("builtin");
        let set = ToolSet::builtin(&root);
        assert_eq!(set.names(), vec!["read_file", "list_dir", "now"]);
        for spec in set.specs() {
            assert_eq!(spec.parameters["type"], json!("object"));
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn register_replaces_a_duplicate_name() {
        let mut set = ToolSet::new();
        set.register(NowTool).register(NowTool);
        assert_eq!(set.names(), vec!["now"]);
        assert_eq!(set.specs().len(), 1);
    }

    #[test]
    fn unknown_tools_are_reported() {
        let set = ToolSet::new();
        let error = futures_block_on(set.run("shell", json!({}))).unwrap_err();
        assert_eq!(error, AgentError::UnknownTool("shell".into()));
    }

    #[test]
    fn now_is_iso8601_utc() {
        let text = futures_block_on(NowTool.run(json!({}))).unwrap();
        assert!(text.ends_with('Z'));
        assert_eq!(text.len(), 20, "unexpected timestamp: {text}");
        assert_eq!(&text[10..11], "T");
    }

    #[test]
    fn epoch_formats_as_the_unix_epoch() {
        assert_eq!(format_iso8601(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        let later = UNIX_EPOCH + std::time::Duration::from_secs(1_767_225_600);
        assert_eq!(format_iso8601(later), "2026-01-01T00:00:00Z");
    }

    /// Minimal single-threaded executor so sync tests can poll a boxed tool
    /// future without building a runtime per assertion.
    fn futures_block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(future)
    }
}
