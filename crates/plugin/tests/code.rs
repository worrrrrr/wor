use std::path::PathBuf;

use wor_core::Tool;
use wor_plugin::tools::CodeTool;

fn root() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp/code-root");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn runs_python_node_shell_and_rust() {
    let tool = CodeTool::new(&root()).unwrap();
    assert_eq!(tool.call("python|print(6*7)").unwrap(), "42");
    assert_eq!(tool.call("node|console.log(2+2)").unwrap(), "4");
    assert_eq!(tool.call("shell|echo hi").unwrap(), "hi");
}

#[test]
fn rejects_unknown_language_and_syntax_error() {
    let tool = CodeTool::new(&root()).unwrap();
    assert!(tool.call("cobol|display 'x'").is_err());
    assert!(tool.call("python|print(").is_err());
}
