use std::path::PathBuf;
use std::time::Duration;

use wor_core::Tool;
use wor_plugin::lsp::{LspConfig, LspDiagnosticsTool, diagnose};

fn workspace(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const FAKE_SERVER: &str = r#"
import sys, json

def read():
    headers = {}
    while True:
        line = sys.stdin.buffer.readline()
        if not line:
            return None
        line = line.decode('utf-8').strip()
        if not line:
            break
        key, value = line.split(':', 1)
        headers[key.lower().strip()] = value.strip()
    length = int(headers['content-length'])
    return json.loads(sys.stdin.buffer.read(length))

def send(obj):
    body = json.dumps(obj).encode('utf-8')
    sys.stdout.buffer.write(b'Content-Length: ' + str(len(body)).encode() + b'\r\n\r\n' + body)
    sys.stdout.buffer.flush()

msg = read()
send({"jsonrpc": "2.0", "id": msg["id"], "result": {"capabilities": {}}})
read()
msg = read()
uri = msg["params"]["textDocument"]["uri"]
send({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {
    "uri": uri,
    "diagnostics": [{"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}},
                     "severity": 1, "message": "fake error", "source": "fake"}]
}})
while True:
    if read() is None:
        break
"#;

#[test]
fn lsp_client_collects_publish_diagnostics() {
    let dir = workspace("lsp-fake");
    let script = dir.join("fake_lsp.py");
    std::fs::write(&script, FAKE_SERVER).unwrap();
    let file = dir.join("a.rs");
    std::fs::write(&file, "fn main() {}\n").unwrap();

    let config = LspConfig::fake_python(&script);
    let diagnostics = diagnose(
        &dir,
        &file,
        &config,
        Duration::from_secs(5),
        Duration::from_millis(100),
    )
    .unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].message, "fake error");
    assert_eq!(diagnostics[0].severity, "error");
    assert_eq!(diagnostics[0].source, "fake");
}

#[test]
fn lsp_tool_formats_diagnostics() {
    let dir = workspace("lsp-tool");
    let script = dir.join("fake_lsp.py");
    std::fs::write(&script, FAKE_SERVER).unwrap();
    std::fs::write(dir.join("a.rs"), "fn main() {}\n").unwrap();
    let tool = LspDiagnosticsTool::with_config(&dir, LspConfig::fake_python(&script)).unwrap();
    let output = tool.call("a.rs").unwrap();
    assert!(output.contains("fake error"), "{output}");
    assert!(output.contains("error"), "{output}");
}
