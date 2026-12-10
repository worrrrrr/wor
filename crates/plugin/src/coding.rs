use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use serde_json::json;
use wor_core::Tool;

#[derive(Clone)]
struct Workspace {
    root: PathBuf,
}

impl Workspace {
    fn new(root: &Path) -> Result<Self> {
        Ok(Self { root: root.canonicalize().context("workspace root does not exist")? })
    }

    fn path(&self, input: &str) -> Result<PathBuf> {
        let input = input.trim();
        if input.is_empty() {
            bail!("path is empty");
        }
        let path = Path::new(input);
        if path.is_absolute() {
            bail!("absolute paths are not allowed");
        }
        for component in path.components() {
            if matches!(component, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
                bail!("path escapes the workspace: {input}");
            }
        }
        Ok(self.root.join(path))
    }

    fn read(&self, input: &str) -> Result<String> {
        let path = self.path(input)?;
        let meta = std::fs::metadata(&path)
            .with_context(|| format!("cannot stat {}", path.display()))?;
        if meta.len() > 2 * 1024 * 1024 {
            bail!("file is larger than 2 MiB");
        }
        Ok(std::fs::read_to_string(&path)?)
    }
}

pub struct ReadFileTool(Arc<Workspace>);

impl Tool for ReadFileTool {
    fn name(&self) -> &str { "read_file" }
    fn description(&self) -> &str { "read_file <path> — print a UTF-8 file" }
    fn call(&self, args: &str) -> Result<String> { self.0.read(args) }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        }))
    }
}

pub struct WriteFileTool(Arc<Workspace>);

impl Tool for WriteFileTool {
    fn name(&self) -> &str { "write_file" }
    fn description(&self) -> &str { "write_file <path>\n<content> — create or overwrite" }
    fn call(&self, args: &str) -> Result<String> {
        let (path, content) = args
            .split_once('\n')
            .ok_or_else(|| anyhow::anyhow!("usage: write_file <path>\\n<content>"))?;
        let path = self.0.path(path)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        wor_core::atomic_write(&path, content.as_bytes())?;
        Ok(format!("wrote {} bytes to {}", content.len(), path.display()))
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"}
            },
            "required": ["path", "content"]
        }))
    }
}

pub struct ApplyPatchTool(Arc<Workspace>);

impl Tool for ApplyPatchTool {
    fn name(&self) -> &str { "apply_patch" }
    fn description(&self) -> &str {
        "apply_patch <path>\n<old text>\n---\n<new text> — replace exactly one occurrence"
    }
    fn call(&self, args: &str) -> Result<String> {
        let (path, rest) = args
            .split_once('\n')
            .ok_or_else(|| anyhow::anyhow!("usage: apply_patch <path>\\n<old>\\n---\\n<new>"))?;
        let (old, new) = rest
            .split_once("\n---\n")
            .ok_or_else(|| anyhow::anyhow!("patch needs a line containing ---"))?;
        if old.is_empty() {
            bail!("old text must not be empty");
        }
        let target = self.0.path(path)?;
        let content = std::fs::read_to_string(&target)?;
        let count = content.matches(old).count();
        if count != 1 {
            bail!("old text occurs {count} times; expected exactly once");
        }
        let updated = content.replacen(old, new, 1);
        wor_core::atomic_write(&target, updated.as_bytes())?;
        Ok(format!("patched {}", target.display()))
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "old": {"type": "string"},
                "new": {"type": "string"}
            },
            "required": ["path", "old", "new"]
        }))
    }
}

pub struct ListDirTool(Arc<Workspace>);

impl Tool for ListDirTool {
    fn name(&self) -> &str { "list_dir" }
    fn description(&self) -> &str { "list_dir [path] — list entries (dirs end with /)" }
    fn call(&self, args: &str) -> Result<String> {
        let rel = if args.trim().is_empty() { "." } else { args.trim() };
        let dir = self.0.path(rel)?;
        let mut entries: Vec<String> = std::fs::read_dir(&dir)?
            .map(|entry| {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().to_string();
                let is_dir = entry.file_type()?.is_dir();
                Ok(if is_dir { format!("{name}/") } else { name })
            })
            .collect::<Result<Vec<_>>>()?;
        entries.sort();
        Ok(entries.join("\n"))
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(json!({
            "type": "object",
            "properties": {"path": {"type": "string"}}
        }))
    }
}

pub struct SearchTextTool(Arc<Workspace>);

fn walk(root: &Path, dir: &Path, pattern: &str, out: &mut Vec<String>) -> Result<()> {
    if out.len() >= 200 {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if matches!(name.as_str(), ".git" | "target" | "node_modules" | ".wstack") {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            walk(root, &path, pattern, out)?;
        } else if entry.file_type()?.is_file() {
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            for (i, line) in text.lines().enumerate() {
                if line.contains(pattern) {
                    let rel = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(format!("{}:{}: {}", rel, i + 1, line.trim()));
                    if out.len() >= 200 {
                        return Ok(());
                    }
                }
            }
        }
    }
    Ok(())
}

impl Tool for SearchTextTool {
    fn name(&self) -> &str { "search_text" }
    fn description(&self) -> &str { "search_text <pattern> — literal search, max 200 hits" }
    fn call(&self, args: &str) -> Result<String> {
        let pattern = args.trim();
        if pattern.is_empty() {
            bail!("pattern is empty");
        }
        let mut out = Vec::new();
        walk(&self.0.root, &self.0.root, pattern, &mut out)?;
        if out.is_empty() {
            Ok("no matches".to_string())
        } else {
            Ok(out.join("\n"))
        }
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(json!({
            "type": "object",
            "properties": {"pattern": {"type": "string"}},
            "required": ["pattern"]
        }))
    }
}

pub struct RunCommandTool {
    root: PathBuf,
    timeout_secs: u64,
}

impl Tool for RunCommandTool {
    fn name(&self) -> &str { "run_command" }
    fn description(&self) -> &str { "run_command <command> — run a shell command in the workspace (permission required)" }
    fn call(&self, args: &str) -> Result<String> {
        let command = normalize_shell(args.trim());
        if command.is_empty() {
            bail!("command is empty");
        }
        let policy = wor_sandbox::SandboxPolicy::new(
            &self.root,
            std::time::Duration::from_secs(self.timeout_secs.max(1)),
            1 << 20,
        )?;
        #[cfg(windows)]
        let output = wor_sandbox::run(&policy, "cmd", &["/C", &command])?;
        #[cfg(not(windows))]
        let output = wor_sandbox::run(&policy, "sh", &["-c", &command])?;
        Ok(format!(
            "exit={:?} timed_out={}\nstdout:\n{}\nstderr:\n{}",
            output.code,
            output.timed_out,
            output.stdout.trim(),
            output.stderr.trim()
        ))
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(json!({
            "type": "object",
            "properties": {"command": {"type": "string"}},
            "required": ["command"]
        }))
    }
}

fn normalize_shell(command: &str) -> String {
    let command = command.trim();
    if !cfg!(windows) {
        return command.to_string();
    }
    if let Some(rest) = command.strip_prefix("cat ") {
        return format!("type {rest}");
    }
    if command == "ls" {
        return "dir".to_string();
    }
    if let Some(rest) = command.strip_prefix("ls ") {
        return format!("dir {rest}");
    }
    if let Some(rest) = command.strip_prefix("rm ") {
        return format!("del {rest}");
    }
    if let Some(rest) = command.strip_prefix("grep ") {
        return format!("findstr {rest}");
    }
    if command == "pwd" {
        return "cd".to_string();
    }
    command.to_string()
}

pub struct GitStatusTool {
    root: PathBuf,
}

impl Tool for GitStatusTool {
    fn name(&self) -> &str { "git_status" }
    fn description(&self) -> &str { "git_status — short status" }
    fn call(&self, _args: &str) -> Result<String> {
        let policy = wor_sandbox::SandboxPolicy::new(&self.root, std::time::Duration::from_secs(15), 1 << 20)?;
        let output = wor_sandbox::run(&policy, "git", &["status", "--short"])?;
        Ok(format!("{}{}", output.stdout, output.stderr))
    }
}

pub struct GitDiffTool {
    root: PathBuf,
}

impl Tool for GitDiffTool {
    fn name(&self) -> &str { "git_diff" }
    fn description(&self) -> &str { "git_diff — unstaged diff" }
    fn call(&self, _args: &str) -> Result<String> {
        let policy = wor_sandbox::SandboxPolicy::new(&self.root, std::time::Duration::from_secs(15), 1 << 20)?;
        let output = wor_sandbox::run(&policy, "git", &["diff"])?;
        Ok(format!("{}{}", output.stdout, output.stderr))
    }
}

/// Register all coding tools for a workspace root.
pub fn register_coding_tools(
    registry: &mut crate::ToolRegistry,
    root: &Path,
) -> Result<()> {
    let ctx = Arc::new(Workspace::new(root)?);
    registry.register(Box::new(ReadFileTool(ctx.clone())));
    registry.register(Box::new(WriteFileTool(ctx.clone())));
    registry.register(Box::new(ApplyPatchTool(ctx.clone())));
    registry.register(Box::new(ListDirTool(ctx.clone())));
    registry.register(Box::new(SearchTextTool(ctx)));
    let root = root.canonicalize()?;
    registry.register(Box::new(RunCommandTool { root: root.clone(), timeout_secs: 60 }));
    registry.register(Box::new(GitStatusTool { root: root.clone() }));
    registry.register(Box::new(GitDiffTool { root: root.clone() }));
    registry.register(Box::new(crate::lsp::LspDiagnosticsTool::new(&root)?));
    Ok(())
}
