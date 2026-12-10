use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use wor_client::{ChatClient, ChatMessage, OpenAiClient, OpenAiConfig};

const SERVER: &str = r#"
import http.server, json, sys

class Handler(http.server.BaseHTTPRequestHandler):
    count = 0

    def do_POST(self):
        length = int(self.headers.get('content-length', '0'))
        body = json.loads(self.rfile.read(length))
        if body.get('stream'):
            self.send_response(200)
            self.send_header('Content-Type', 'text/event-stream')
            self.end_headers()
            for text in ['hel', 'lo']:
                chunk = {'choices': [{'delta': {'content': text}}]}
                self.wfile.write(('data: ' + json.dumps(chunk) + '\n\n').encode())
                self.wfile.flush()
            self.wfile.write(b'data: [DONE]\n\n')
            self.wfile.flush()
            return

        Handler.count += 1
        if Handler.count < 3:
            self.send_response(500)
            self.send_header('Content-Length', '4')
            self.end_headers()
            self.wfile.write(b'fail')
            return

        payload = json.dumps({'choices': [{'message': {'content': 'ok'}}]}).encode()
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, *args):
        pass

srv = http.server.HTTPServer(('127.0.0.1', 0), Handler)
open(sys.argv[1], 'w').write(str(srv.server_port))
srv.serve_forever()
"#;

fn start_server(name: &str) -> (Child, u16) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("server.py");
    let port_file = dir.join("port.txt");
    std::fs::write(&script, SERVER).unwrap();
    let child = Command::new("python")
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
    let port = std::fs::read_to_string(&port_file).unwrap().trim().parse().unwrap();
    (child, port)
}

#[test]
fn streams_sse_content_deltas() {
    let (mut child, port) = start_server("client-stream");
    let config = OpenAiConfig::new(format!("http://127.0.0.1:{port}/v1"), "test", "model");
    let client = OpenAiClient::new(config).unwrap();
    let messages = vec![ChatMessage::user("hi")];
    let mut deltas = Vec::new();
    let response = client
        .stream(&messages, &[], &mut |delta| deltas.push(delta.to_string()))
        .unwrap();
    assert_eq!(response.content, "hello");
    assert_eq!(deltas, vec!["hel", "lo"]);
    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn retries_on_500_until_success() {
    let (mut child, port) = start_server("client-retry");
    let config = OpenAiConfig::new(format!("http://127.0.0.1:{port}/v1"), "test", "model");
    let client = OpenAiClient::new(config).unwrap();
    let messages = vec![ChatMessage::user("hi")];
    assert_eq!(client.complete(&messages).unwrap(), "ok");
    let _ = child.kill();
    let _ = child.wait();
}
