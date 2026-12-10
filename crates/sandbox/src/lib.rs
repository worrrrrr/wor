use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

/// Best-effort execution policy. This is **not** an OS security boundary;
/// it limits cwd, time and output, and must not be described as a container.
#[derive(Debug, Clone)]
pub struct SandboxPolicy {
    pub root: PathBuf,
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

impl SandboxPolicy {
    pub fn new(
        root: impl Into<PathBuf>,
        timeout: Duration,
        max_output_bytes: usize,
    ) -> Result<Self> {
        let root = root.into();
        let root = root
            .canonicalize()
            .with_context(|| format!("sandbox root does not exist: {}", root.display()))?;
        if max_output_bytes == 0 {
            bail!("max_output_bytes must be > 0");
        }
        Ok(Self {
            root,
            timeout,
            max_output_bytes,
        })
    }
}

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

/// Resolve a relative path and refuse anything that leaves the sandbox root.
pub fn resolve_path(root: &Path, relative: &str) -> Result<PathBuf> {
    let rel = Path::new(relative);
    if rel.is_absolute() {
        bail!("absolute paths are not allowed");
    }
    let root = root.canonicalize()?;
    let joined = root.join(rel);
    let parent = joined.parent().unwrap_or(&root);
    let parent = parent
        .canonicalize()
        .with_context(|| format!("parent does not exist: {}", parent.display()))?;
    if !parent.starts_with(&root) {
        bail!("path escapes the sandbox root");
    }
    Ok(joined)
}

pub fn run(policy: &SandboxPolicy, program: &str, args: &[&str]) -> Result<CommandOutput> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(&policy.root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("cannot start '{program}'"))?;

    let max = policy.max_output_bytes as u64;
    let stdout = child.stdout.take().expect("stdout pipe");
    let stderr = child.stderr.take().expect("stderr pipe");
    let out_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.take(max).read_to_end(&mut buf);
        buf
    });
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr.take(max).read_to_end(&mut buf);
        buf
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() >= policy.timeout {
            timed_out = true;
            let _ = child.kill();
            break child.wait()?;
        }
        std::thread::sleep(Duration::from_millis(10));
    };

    let stdout = out_thread.join().unwrap_or_default();
    let stderr = err_thread.join().unwrap_or_default();
    Ok(CommandOutput {
        code: status.code(),
        stdout: String::from_utf8_lossy(&stdout).to_string(),
        stderr: String::from_utf8_lossy(&stderr).to_string(),
        timed_out,
    })
}
