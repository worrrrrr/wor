use std::path::PathBuf;

use wor_core::Tool;
use wor_plugin::ToolRegistry;
use wor_plugin::coding::register_coding_tools;

fn root(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn registry(root: &std::path::Path) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    register_coding_tools(&mut registry, root).unwrap();
    registry
}

#[test]
fn read_write_patch_list_and_search() {
    let dir = root("coding-basic");
    std::fs::write(dir.join("hello.txt"), "hello world\n").unwrap();
    let r = registry(&dir);

    assert!(r.call("read_file", "hello.txt").unwrap().contains("hello world"));
    r.call("write_file", "src/main.rs\nfn main() {}\n").unwrap();
    assert!(dir.join("src/main.rs").exists());
    r.call("apply_patch", "hello.txt\nworld\n---\nrust").unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("hello.txt")).unwrap(), "hello rust\n");
    assert!(r.call("list_dir", "src").unwrap().contains("main.rs"));
    assert!(r.call("search_text", "fn main").unwrap().contains("src/main.rs"));
    assert!(r.call("apply_patch", "hello.txt\nmissing\n---\nx").is_err());
}

#[test]
fn rejects_path_escape_and_runs_commands() {
    let dir = root("coding-run");
    let r = registry(&dir);
    assert!(r.call("read_file", "../secret").is_err());
    assert!(r.call("write_file", "C:\\Windows\\x\nbad").is_err());
    let out = r.call("run_command", "echo hi").unwrap();
    assert!(out.contains("hi"), "{out}");
}

#[test]
fn specs_expose_string_arguments() {
    let dir = root("coding-specs");
    let r = registry(&dir);
    let specs = r.specs();
    assert!(specs.iter().any(|s| s.name == "apply_patch"));
    let spec = specs.iter().find(|s| s.name == "read_file").unwrap();
    assert_eq!(spec.parameters["required"][0], "path");
}
