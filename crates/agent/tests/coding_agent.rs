use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use wor_agent::coding::CodingAgent;
use wor_agent::permission::{AllowAll, PermissionMode};
use wor_client::{ChatClient, ChatMessage, ChatResponse, ToolCall};
use wor_core::ToolSpec;

struct ScriptedClient {
    responses: Mutex<VecDeque<ChatResponse>>,
    native: bool,
    seen: Mutex<Vec<String>>,
}

impl ChatClient for ScriptedClient {
    fn complete(&self, messages: &[ChatMessage]) -> anyhow::Result<String> {
        let response = self.responses.lock().unwrap().pop_front().unwrap_or_default();
        self.seen
            .lock()
            .unwrap()
            .push(messages.last().map(|m| m.content.clone()).unwrap_or_default());
        Ok(response.content)
    }

    fn complete_with_tools(
        &self,
        messages: &[ChatMessage],
        _tools: &[ToolSpec],
    ) -> anyhow::Result<ChatResponse> {
        self.seen
            .lock()
            .unwrap()
            .push(messages.last().map(|m| m.content.clone()).unwrap_or_default());
        Ok(self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| ChatResponse { content: "done".into(), tool_calls: vec![] }))
    }

    fn supports_native_tools(&self) -> bool {
        self.native
    }
}

fn scripted(responses: Vec<ChatResponse>) -> Arc<ScriptedClient> {
    Arc::new(ScriptedClient {
        responses: Mutex::new(VecDeque::from(responses)),
        native: true,
        seen: Mutex::new(Vec::new()),
    })
}

fn call(id: &str, name: &str, args: &str) -> ChatResponse {
    ChatResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: id.into(),
            name: name.into(),
            arguments: serde_json::json!({"args": args}).to_string(),
        }],
    }
}

fn workspace(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn coding_agent_fixes_a_failing_python_test_end_to_end() {
    let dir = workspace("coding-agent-e2e");
    std::fs::write(dir.join("calcmod.py"), "def add(a, b):\n    return a - b\n").unwrap();
    std::fs::write(
        dir.join("test_calc.py"),
        "from calcmod import add\nassert add(2, 3) == 5\nprint('ok')\n",
    )
    .unwrap();

    let client = scripted(vec![
        call("c1", "read_file", "calcmod.py"),
        call("c2", "apply_patch", "calcmod.py\n    return a - b\n---\n    return a + b"),
        call("c3", "run_command", "python test_calc.py"),
        ChatResponse { content: "fixed add() and test passes".into(), tool_calls: vec![] },
    ]);
    let mut agent = CodingAgent::new(
        dir.clone(),
        client,
        PermissionMode::Allow,
        Some(Arc::new(AllowAll)),
        10,
    )
    .unwrap();

    let result = agent.run_task("fix add so the test passes").unwrap();
    assert_eq!(result.answer, "fixed add() and test passes");
    assert!(std::fs::read_to_string(dir.join("calcmod.py")).unwrap().contains("a + b"));
    assert!(result.trace.iter().any(|line| line.contains("exit=Some(0)")), "{:?}", result.trace);
    assert!(result.trace.iter().any(|line| line.contains("ok")), "{:?}", result.trace);
}

#[test]
fn read_only_mode_blocks_writes() {
    let dir = workspace("coding-agent-readonly");
    std::fs::write(dir.join("a.txt"), "old").unwrap();
    let client = scripted(vec![
        call("c1", "write_file", "a.txt\nnew"),
        ChatResponse { content: "stopped".into(), tool_calls: vec![] },
    ]);
    let mut agent = CodingAgent::new(dir.clone(), client, PermissionMode::ReadOnly, None, 4).unwrap();
    let result = agent.run_task("change the file").unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "old");
    assert!(result.trace.iter().any(|line| line.contains("permission denied")), "{:?}", result.trace);
}

#[test]
fn text_protocol_fallback_works_without_native_tools() {
    let dir = workspace("coding-agent-text");
    std::fs::write(dir.join("a.txt"), "hello").unwrap();
    let client = Arc::new(ScriptedClient {
        responses: Mutex::new(VecDeque::from(vec![
            ChatResponse { content: "TOOL read_file a.txt".into(), tool_calls: vec![] },
            ChatResponse { content: "read it".into(), tool_calls: vec![] },
        ])),
        native: false,
        seen: Mutex::new(Vec::new()),
    });
    let mut agent = CodingAgent::new(dir, client, PermissionMode::ReadOnly, None, 4).unwrap();
    let result = agent.run_task("read a.txt").unwrap();
    assert_eq!(result.answer, "read it");
    assert!(result.trace.iter().any(|line| line.contains("← hello")), "{:?}", result.trace);
}

struct CaptureClient {
    systems: Mutex<Vec<String>>,
}

impl ChatClient for CaptureClient {
    fn complete(&self, messages: &[ChatMessage]) -> anyhow::Result<String> {
        if let Some(first) = messages.first() {
            if first.role == "system" {
                self.systems.lock().unwrap().push(first.content.clone());
            }
        }
        Ok("done".to_string())
    }
}

#[test]
fn system_prompt_injects_a_bounded_repo_map() {
    let dir = workspace("coding-agent-repomap");
    std::fs::write(dir.join("calcmod.py"), "def add(a, b):\n    return a + b\n").unwrap();
    let client = Arc::new(CaptureClient { systems: Mutex::new(Vec::new()) });
    let mut agent = CodingAgent::new(
        dir,
        client.clone(),
        PermissionMode::ReadOnly,
        None,
        2,
    )
    .unwrap()
    .with_context_budget(600);
    agent.run_task("fix calcmod add").unwrap();
    let systems = client.systems.lock().unwrap();
    let prompt = systems.first().expect("system prompt");
    assert!(prompt.contains("Repository map"), "{prompt}");
    assert!(prompt.contains("calcmod.py"), "{prompt}");
}

struct StreamingClient;

impl ChatClient for StreamingClient {
    fn complete(&self, _messages: &[ChatMessage]) -> anyhow::Result<String> {
        Ok("hello".into())
    }

    fn complete_with_tools(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolSpec],
    ) -> anyhow::Result<ChatResponse> {
        Ok(ChatResponse { content: "hello".into(), tool_calls: vec![] })
    }

    fn supports_native_tools(&self) -> bool {
        true
    }

    fn supports_streaming(&self) -> bool {
        true
    }

    fn stream(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolSpec],
        on_delta: &mut dyn FnMut(&str),
    ) -> anyhow::Result<ChatResponse> {
        on_delta("hel");
        on_delta("lo");
        Ok(ChatResponse { content: "hello".into(), tool_calls: vec![] })
    }
}

#[test]
fn streaming_deltas_reach_the_reporter() {
    let dir = workspace("coding-agent-stream");
    let (tx, rx) = std::sync::mpsc::channel();
    let mut agent = CodingAgent::new(
        dir,
        Arc::new(StreamingClient),
        PermissionMode::ReadOnly,
        None,
        2,
    )
    .unwrap()
    .with_streaming(true)
    .with_reporter(tx);
    let result = agent.run_task("say hello").unwrap();
    assert_eq!(result.answer, "hello");
    let mut deltas = Vec::new();
    while let Ok(event) = rx.try_recv() {
        if let wor_agent::coding::CodingEvent::Delta(text) = event {
            deltas.push(text);
        }
    }
    assert_eq!(deltas, vec!["hel", "lo"]);
}

#[test]
fn nested_quoted_arguments_are_unquoted() {
    let raw = serde_json::json!({"args": "\"a.rs\""}).to_string();
    assert_eq!(wor_agent::coding::parse_arguments(&raw), "a.rs");
}
