use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wor_core::Tool;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub name: String,
    #[serde(default = "default_transport")]
    pub transport: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub url: Option<String>,
}

fn default_transport() -> String {
    "stdio".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfig {
    #[serde(default)]
    pub servers: Vec<McpServerConfig>,
}

impl McpConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read MCP config {}", path.display()))?;
        Ok(serde_json::from_str(&raw)?)
    }
}

#[derive(Debug, Clone)]
pub struct McpToolInfo {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

enum Transport {
    Stdio {
        child: Child,
        stdin: ChildStdin,
        rx: mpsc::Receiver<Value>,
    },
    Http {
        url: String,
        agent: ureq::Agent,
        session: Option<String>,
    },
}

pub struct McpClient {
    name: String,
    transport: Transport,
    next_id: i64,
    tools: Vec<McpToolInfo>,
}

impl McpClient {
    pub fn connect_stdio(name: &str, command: &str, args: &[String]) -> Result<Self> {
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("cannot start MCP server '{command}'"))?;
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(value) = serde_json::from_str::<Value>(&line) {
                    if tx.send(value).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(Self {
            name: name.to_string(),
            transport: Transport::Stdio { child, stdin, rx },
            next_id: 1,
            tools: Vec::new(),
        })
    }

    pub fn connect_http(name: &str, url: &str) -> Result<Self> {
        let tls = ureq::native_tls::TlsConnector::new().context("cannot create TLS connector")?;
        let agent = ureq::AgentBuilder::new()
            .tls_connector(std::sync::Arc::new(tls))
            .timeout(Duration::from_secs(30))
            .build();
        Ok(Self {
            name: name.to_string(),
            transport: Transport::Http { url: url.to_string(), agent, session: None },
            next_id: 1,
            tools: Vec::new(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn tools(&self) -> &[McpToolInfo] {
        &self.tools
    }

    fn send_stdio(&mut self, value: &Value) -> Result<()> {
        if let Transport::Stdio { stdin, .. } = &mut self.transport {
            let line = serde_json::to_string(value)?;
            writeln!(stdin, "{line}")?;
            stdin.flush()?;
            return Ok(());
        }
        bail!("not a stdio transport");
    }

    fn handle_server_message(&mut self, message: &Value) -> Result<()> {
        let Some(method) = message.get("method").and_then(|v| v.as_str()) else {
            return Ok(());
        };
        let Some(id) = message.get("id") else {
            return Ok(());
        };
        let result = match method {
            "ping" => json!({}),
            "roots/list" => json!({"roots": []}),
            _ => Value::Null,
        };
        self.send_stdio(&json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    fn request_stdio(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        self.send_stdio(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let name = self.name.clone();
        loop {
            let message = {
                let rx = match &mut self.transport {
                    Transport::Stdio { rx, .. } => rx,
                    _ => bail!("not a stdio transport"),
                };
                rx.recv_timeout(Duration::from_secs(30))
                    .with_context(|| format!("MCP server '{name}' did not answer {method}"))?
            };
            if message.get("method").is_none()
                && message.get("id").and_then(|v| v.as_i64()) == Some(id)
            {
                if let Some(error) = message.get("error") {
                    bail!("MCP error: {error}");
                }
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
            self.handle_server_message(&message)?;
        }
    }

    fn post_http(&mut self, body: Value) -> Result<Value> {
        let (url, agent, session) = match &mut self.transport {
            Transport::Http { url, agent, session } => (url.clone(), agent.clone(), session.clone()),
            _ => bail!("not an HTTP transport"),
        };
        let mut request = agent
            .post(&url)
            .set("Content-Type", "application/json")
            .set("Accept", "application/json, text/event-stream");
        if let Some(session) = &session {
            request = request.set("Mcp-Session-Id", session);
        }
        match request.send_json(body) {
            Ok(response) => {
                if let Some(id) = response.header("Mcp-Session-Id") {
                    if let Transport::Http { session, .. } = &mut self.transport {
                        *session = Some(id.to_string());
                    }
                }
                let text = response.into_string()?;
                if text.trim().is_empty() {
                    return Ok(Value::Null);
                }
                parse_http_body(&text)
            }
            Err(ureq::Error::Status(code, response)) => {
                let text = response.into_string().unwrap_or_default();
                bail!("MCP HTTP {code}: {}", text.trim());
            }
            Err(err) => bail!("MCP HTTP request failed: {err}"),
        }
    }

    fn request_http(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let value = self.post_http(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        if let Some(error) = value.get("error") {
            bail!("MCP error: {error}");
        }
        Ok(value.get("result").cloned().unwrap_or(Value::Null))
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        match &self.transport {
            Transport::Stdio { .. } => self.request_stdio(method, params),
            Transport::Http { .. } => self.request_http(method, params),
        }
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        let value = json!({"jsonrpc": "2.0", "method": method, "params": params});
        match &mut self.transport {
            Transport::Stdio { .. } => self.send_stdio(&value),
            Transport::Http { .. } => {
                let _ = self.post_http(value)?;
                Ok(())
            }
        }
    }

    pub fn initialize(&mut self) -> Result<()> {
        self.request(
            "initialize",
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "wor-harness", "version": "0.1"}
            }),
        )?;
        self.notify("notifications/initialized", json!({}))?;
        Ok(())
    }

    pub fn list_tools(&mut self) -> Result<Vec<McpToolInfo>> {
        let result = self.request("tools/list", json!({}))?;
        let tools: Vec<McpToolInfo> = result
            .get("tools")
            .and_then(|v| v.as_array())
            .map(|items| {
                items
                    .iter()
                    .map(|tool| McpToolInfo {
                        name: tool.get("name").and_then(|v| v.as_str()).unwrap_or("tool").to_string(),
                        description: tool
                            .get("description")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        input_schema: tool
                            .get("inputSchema")
                            .cloned()
                            .unwrap_or_else(|| json!({"type": "object", "properties": {}})),
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.tools = tools.clone();
        Ok(tools)
    }

    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<String> {
        let result = self.request(
            "tools/call",
            json!({"name": name, "arguments": arguments}),
        )?;
        let is_error = result.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
        let text = result
            .get("content")
            .and_then(|v| v.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        if item.get("type").and_then(|v| v.as_str()) == Some("text") {
                            item.get("text").and_then(|v| v.as_str())
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        if is_error {
            bail!("MCP tool error: {text}");
        }
        if text.is_empty() {
            Ok(result.to_string())
        } else {
            Ok(text)
        }
    }
}

impl Drop for McpClient {
    fn drop(&mut self) {
        if let Transport::Stdio { child, .. } = &mut self.transport {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn parse_http_body(text: &str) -> Result<Value> {
    if text.trim_start().starts_with("event:") || text.contains("\ndata:") {
        for line in text.lines() {
            if let Some(data) = line.strip_prefix("data:") {
                let data = data.trim();
                if data.starts_with('{') {
                    return Ok(serde_json::from_str(data)?);
                }
            }
        }
        bail!("MCP SSE response had no JSON data");
    }
    Ok(serde_json::from_str(text)?)
}

fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect()
}

struct McpToolAdapter {
    client: Arc<Mutex<McpClient>>,
    name: String,
    description: String,
    schema: Value,
    tool: String,
}

impl Tool for McpToolAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn call(&self, args: &str) -> Result<String> {
        let arguments = serde_json::from_str::<Value>(args).unwrap_or_else(|_| json!({"input": args}));
        let arguments = if arguments.is_object() {
            arguments
        } else {
            json!({"input": arguments})
        };
        let mut client = self.client.lock().expect("MCP client lock");
        client.call_tool(&self.tool, arguments)
    }

    fn parameters(&self) -> Option<Value> {
        Some(self.schema.clone())
    }
}

pub fn connect_all(config: &McpConfig) -> Result<Vec<McpClient>> {
    let mut clients = Vec::new();
    for server in &config.servers {
        let mut client = match server.transport.as_str() {
            "stdio" => {
                let command = server
                    .command
                    .as_deref()
                    .ok_or_else(|| anyhow::anyhow!("MCP server '{}' needs a command", server.name))?;
                McpClient::connect_stdio(&server.name, command, &server.args)?
            }
            "http" => {
                let url = server
                    .url
                    .as_deref()
                    .ok_or_else(|| anyhow::anyhow!("MCP server '{}' needs a url", server.name))?;
                McpClient::connect_http(&server.name, url)?
            }
            other => bail!("unknown MCP transport '{other}'"),
        };
        client.initialize()?;
        client.list_tools()?;
        clients.push(client);
    }
    Ok(clients)
}

pub fn register_mcp_tools(
    registry: &mut crate::ToolRegistry,
    clients: Vec<McpClient>,
) -> Result<()> {
    for client in clients {
        let server = client.name().to_string();
        let tools = client.tools().to_vec();
        let client = Arc::new(Mutex::new(client));
        for tool in tools {
            let name = format!("mcp_{}_{}", sanitize(&server), sanitize(&tool.name));
            let description = format!("[{}] {}", server, tool.description);
            registry.register(Box::new(McpToolAdapter {
                client: client.clone(),
                name,
                description,
                schema: tool.input_schema,
                tool: tool.name,
            }));
        }
    }
    Ok(())
}
