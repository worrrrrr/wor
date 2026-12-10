use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;
use wor_plugin::ToolRegistry;
use wor_plugin::mcp::{McpClient, register_mcp_tools};

fn workspace(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const STDIO_SERVER: &str = r#"
import sys, json

def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()

for line in sys.stdin:
    msg = json.loads(line)
    method = msg.get("method")
    msg_id = msg.get("id")
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": msg_id, "result": {
            "protocolVersion": "2024-11-05",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "fake", "version": "1"}
        }})
    elif method == "tools/list":
        send({"jsonrpc": "2.0", "id": msg_id, "result": {"tools": [{
            "name": "echo",
            "description": "echo text",
            "inputSchema": {"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"]}
        }]}})
    elif method == "tools/call":
        text = msg["params"]["arguments"].get("text", "")
        send({"jsonrpc": "2.0", "id": msg_id, "result": {
            "content": [{"type": "text", "text": text}]
        }})
"#;

const HTTP_SERVER: &str = r#"
import http.server, json, sys

class Handler(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get('content-length', '0'))
        req = json.loads(self.rfile.read(length))
        method = req.get('method')
        msg_id = req.get('id')
        if method == 'initialize':
            result = {"protocolVersion": "2024-11-05", "capabilities": {"tools": {}}, "serverInfo": {"name": "fake-http", "version": "1"}}
        elif method == 'tools/list':
            result = {"tools": [{"name": "echo", "description": "echo", "inputSchema": {"type": "object", "properties": {"text": {"type": "string"}}}}]}
        elif method == 'tools/call':
            result = {"content": [{"type": "text", "text": req['params']['arguments'].get('text', '')}]}
        else:
            result = {}
        body = json.dumps({"jsonrpc": "2.0", "id": msg_id, "result": result}).encode()
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass

srv = http.server.HTTPServer(('127.0.0.1', 0), Handler)
open(sys.argv[1], 'w').write(str(srv.server_port))
srv.serve_forever()
"#;

#[test]
fn stdio_mcp_lists_and_calls_tools() {
    let dir = workspace("mcp-stdio");
    let script = dir.join("server.py");
    std::fs::write(&script, STDIO_SERVER).unwrap();
    let mut client = McpClient::connect_stdio(
        "echo",
        "python",
        &[script.display().to_string()],
    )
    .unwrap();
    client.initialize().unwrap();
    let tools = client.list_tools().unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "echo");
    let output = client.call_tool("echo", json!({"text": "hello mcp"})).unwrap();
    assert_eq!(output, "hello mcp");
}

#[test]
fn mcp_tools_register_in_the_registry_with_schema() {
    let dir = workspace("mcp-registry");
    let script = dir.join("server.py");
    std::fs::write(&script, STDIO_SERVER).unwrap();
    let mut client = McpClient::connect_stdio("echo", "python", &[script.display().to_string()]).unwrap();
    client.initialize().unwrap();
    client.list_tools().unwrap();

    let mut registry = ToolRegistry::new();
    register_mcp_tools(&mut registry, vec![client]).unwrap();
    assert!(registry.names().contains(&"mcp_echo_echo"));
    assert_eq!(registry.call("mcp_echo_echo", "{\"text\":\"hi\"}").unwrap(), "hi");
    let specs = registry.specs();
    let spec = specs.iter().find(|s| s.name == "mcp_echo_echo").unwrap();
    assert_eq!(spec.parameters["properties"]["text"]["type"], "string");
}

#[test]
fn http_mcp_lists_and_calls_tools() {
    let dir = workspace("mcp-http");
    let script = dir.join("server.py");
    let port_file = dir.join("port.txt");
    std::fs::write(&script, HTTP_SERVER).unwrap();
    let mut child = Command::new("python")
        .arg(&script)
        .arg(&port_file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    while !port_file.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let port = std::fs::read_to_string(&port_file).unwrap();
    let mut client = McpClient::connect_http("remote", &format!("http://127.0.0.1:{}/mcp", port.trim())).unwrap();
    client.initialize().unwrap();
    let tools = client.list_tools().unwrap();
    assert_eq!(tools[0].name, "echo");
    assert_eq!(client.call_tool("echo", json!({"text": "over http"})).unwrap(), "over http");

    let _ = child.kill();
    let _ = child.wait();
}
