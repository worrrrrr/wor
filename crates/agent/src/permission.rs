use std::io::{self, BufRead, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionMode {
    ReadOnly,
    Ask,
    Allow,
}

impl PermissionMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "read-only" | "readonly" | "ro" => Some(Self::ReadOnly),
            "ask" => Some(Self::Ask),
            "allow" | "yolo" => Some(Self::Allow),
            _ => None,
        }
    }
}

pub trait Approver: Send + Sync {
    fn approve(&self, tool: &str, args: &str) -> bool;
}

pub struct AllowAll;

impl Approver for AllowAll {
    fn approve(&self, _tool: &str, _args: &str) -> bool {
        true
    }
}

pub struct DenyAll;

impl Approver for DenyAll {
    fn approve(&self, _tool: &str, _args: &str) -> bool {
        false
    }
}

/// Interactive approval on stdin. In a TUI this should be replaced by a modal.
pub struct StdinApprover;

impl Approver for StdinApprover {
    fn approve(&self, tool: &str, args: &str) -> bool {
        print!("allow {tool}? args: {}\n[y/N] ", args.replace('\n', "\\n"));
        let _ = io::stdout().flush();
        let mut line = String::new();
        if io::stdin().lock().read_line(&mut line).is_err() {
            return false;
        }
        matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
    }
}

/// Tools that mutate the workspace or execute code.
pub fn is_write_tool(name: &str) -> bool {
    matches!(
        name,
        "write_file" | "apply_patch" | "run_command" | "shell" | "code"
    )
}
