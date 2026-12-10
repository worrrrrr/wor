use std::path::PathBuf;
use std::time::Duration;

use wor_sandbox::{SandboxPolicy, resolve_path, run};

fn root() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp/sandbox-root");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    dir
}

#[test]
fn runs_a_bounded_command_and_captures_output() {
    let root = root();
    let policy = SandboxPolicy::new(&root, Duration::from_secs(5), 1 << 20).unwrap();
    #[cfg(windows)]
    let output = run(&policy, "cmd", &["/C", "echo hello"]).unwrap();
    #[cfg(not(windows))]
    let output = run(&policy, "sh", &["-c", "echo hello"]).unwrap();
    assert_eq!(output.code, Some(0));
    assert!(output.stdout.contains("hello"), "{:?}", output);
}

#[test]
fn times_out_and_kills_the_child() {
    let root = root();
    let policy = SandboxPolicy::new(&root, Duration::from_millis(150), 1 << 20).unwrap();
    #[cfg(windows)]
    let output = run(&policy, "cmd", &["/C", "ping -n 10 127.0.0.1"]).unwrap();
    #[cfg(not(windows))]
    let output = run(&policy, "sh", &["-c", "sleep 5"]).unwrap();
    assert!(output.timed_out, "expected timeout, got {:?}", output);
}

#[test]
fn path_jail_rejects_absolute_and_escaping_paths() {
    let root = root();
    assert!(resolve_path(&root, "../escape.txt").is_err());
    assert!(resolve_path(&root, "C:\\Windows\\win.ini").is_err());
    let inside = resolve_path(&root, "sub/file.txt").unwrap();
    assert!(inside.starts_with(root.canonicalize().unwrap()));
}
