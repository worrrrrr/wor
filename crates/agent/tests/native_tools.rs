use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use wor_agent::{AgentConfig, MAX_TOOL_STEPS, PersonalAgent};
use wor_client::{ChatClient, ChatMessage, ChatResponse, ToolCall};
use wor_core::ToolSpec;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../model/data")
        .join(name)
}

fn test_notes(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let notes = dir.join(name);
    let _ = std::fs::remove_file(&notes);
    notes
}

fn agent_with(name: &str, client: Arc<dyn ChatClient>) -> PersonalAgent {
    PersonalAgent::new(AgentConfig {
        facts: data("facts.tsv"),
        sentences: data("sentences.tsv"),
        notes: test_notes(name),
        user: "wor".into(),
        classifier: None,
        transcript: None,
        shell_root: None,
        code_root: None,
        api: None,
        client: Some(client),
    })
    .unwrap()
}

fn call(id: &str, name: &str, arguments: &str) -> ToolCall {
    ToolCall {
        id: id.into(),
        name: name.into(),
        arguments: arguments.into(),
    }
}

fn tool_call_response(calls: Vec<ToolCall>) -> ChatResponse {
    ChatResponse {
        content: String::new(),
        tool_calls: calls,
    }
}

fn answer(text: &str) -> ChatResponse {
    ChatResponse {
        content: text.into(),
        tool_calls: Vec::new(),
    }
}

/// Scripted provider that speaks the native tool-call protocol.
struct NativeClient {
    replies: Mutex<VecDeque<ChatResponse>>,
    seen: Mutex<Vec<Vec<ChatMessage>>>,
    tools: Mutex<Vec<Vec<ToolSpec>>>,
}

impl NativeClient {
    fn new(replies: Vec<ChatResponse>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(VecDeque::from(replies)),
            seen: Mutex::new(Vec::new()),
            tools: Mutex::new(Vec::new()),
        })
    }

    fn request(&self, n: usize) -> Vec<ChatMessage> {
        self.seen.lock().unwrap()[n].clone()
    }

    fn requests(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

impl ChatClient for NativeClient {
    fn complete(&self, _messages: &[ChatMessage]) -> anyhow::Result<String> {
        panic!("native client should be called through complete_with_tools")
    }

    fn complete_with_tools(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolSpec],
    ) -> anyhow::Result<ChatResponse> {
        self.seen.lock().unwrap().push(messages.to_vec());
        self.tools.lock().unwrap().push(tools.to_vec());
        Ok(self
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("scripted native client ran out of replies"))
    }

    fn supports_native_tools(&self) -> bool {
        true
    }
}

/// Provider that only implements `complete`, so `complete_with_tools` uses its default body
/// and never returns structured tool calls: the text protocol fallback path.
struct TextClient {
    replies: Mutex<VecDeque<String>>,
    seen: Mutex<Vec<Vec<ChatMessage>>>,
}

impl TextClient {
    fn new(replies: Vec<&str>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().map(str::to_string).collect()),
            seen: Mutex::new(Vec::new()),
        })
    }
}

impl ChatClient for TextClient {
    fn complete(&self, messages: &[ChatMessage]) -> anyhow::Result<String> {
        self.seen.lock().unwrap().push(messages.to_vec());
        Ok(self
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("scripted text client ran out of replies"))
    }
}

fn tool_message(messages: &[ChatMessage], id: &str) -> String {
    messages
        .iter()
        .find(|m| m.role == "tool" && m.tool_call_id.as_deref() == Some(id))
        .map(|m| m.content.clone())
        .unwrap_or_else(|| panic!("no tool message for {id}: {messages:?}"))
}

#[test]
fn native_tool_call_runs_and_result_is_visible_to_the_model() {
    let client = NativeClient::new(vec![
        tool_call_response(vec![call(
            "call_1",
            "calc",
            r#"{"expression":"1/3 + 1/6"}"#,
        )]),
        answer("คำตอบคือ 1/2"),
    ]);
    let mut a = agent_with("native-single.jsonl", client.clone());

    let out = a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();
    assert_eq!(out, "คำตอบคือ 1/2");

    assert_eq!(
        client.requests(),
        2,
        "expected one tool turn then an answer"
    );
    let second = client.request(1);
    assert_eq!(tool_message(&second, "call_1"), "1/2");
    assert!(
        second
            .iter()
            .any(|m| m.role == "assistant" && m.tool_calls.is_some()),
        "assistant tool_calls message was not appended: {second:?}"
    );
}

#[test]
fn native_request_sends_real_tool_schemas() {
    let client = NativeClient::new(vec![answer("ok")]);
    let mut a = agent_with("native-schema.jsonl", client.clone());
    a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();

    let tools = client.tools.lock().unwrap()[0].clone();
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
    for expected in ["calc", "astro", "facts", "notes"] {
        assert!(names.contains(&expected), "missing {expected}: {names:?}");
    }
    let calc = tools.iter().find(|t| t.name == "calc").unwrap();
    assert_eq!(
        calc.parameters["properties"]["expression"]["type"],
        "string"
    );
    assert_eq!(calc.parameters["required"][0], "expression");
    assert!(!calc.description.is_empty());
}

#[test]
fn native_two_calls_in_one_response_both_execute() {
    let client = NativeClient::new(vec![
        tool_call_response(vec![
            call("call_a", "calc", r#"{"expression":"2+2"}"#),
            call("call_b", "calc", r#"{"expression":"1/3"}"#),
        ]),
        answer("ได้สองค่า"),
    ]);
    let mut a = agent_with("native-double.jsonl", client.clone());

    let out = a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();
    assert_eq!(out, "ได้สองค่า");

    let second = client.request(1);
    assert_eq!(tool_message(&second, "call_a"), "4");
    assert_eq!(tool_message(&second, "call_b"), "1/3");
}

#[test]
fn text_protocol_still_works_when_provider_returns_no_tool_calls() {
    let client = TextClient::new(vec!["TOOL calc 2+2", "4"]);
    let mut a = agent_with("native-fallback.jsonl", client.clone());

    let out = a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();
    assert_eq!(out, "4");

    let seen = client.seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert!(
        seen[1]
            .iter()
            .any(|m| m.role == "user" && m.content == "TOOL_RESULT: 4"),
        "tool result was not fed back through the text protocol: {:?}",
        seen[1]
    );
}

#[test]
fn always_tool_calling_model_stops_at_the_step_limit() {
    let client = NativeClient::new(
        (0..MAX_TOOL_STEPS + 2)
            .map(|i| {
                tool_call_response(vec![call(
                    &format!("call_{i}"),
                    "calc",
                    r#"{"expression":"1+1"}"#,
                )])
            })
            .collect(),
    );
    let mut a = agent_with("native-limit.jsonl", client.clone());

    let out = a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();
    assert!(
        out.contains("หยุดหลังจากใช้ tool ครบ 4 ขั้น"),
        "limit note missing: {out}"
    );
    assert_eq!(client.requests(), MAX_TOOL_STEPS);
}

#[test]
fn native_tool_error_is_fed_back_and_the_run_continues() {
    let client = NativeClient::new(vec![
        tool_call_response(vec![call("call_bad", "no_such_tool", r#"{"args":"x"}"#)]),
        answer("จบแล้ว"),
    ]);
    let mut a = agent_with("native-error.jsonl", client.clone());

    let out = a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();
    assert_eq!(out, "จบแล้ว");

    let second = client.request(1);
    let error = tool_message(&second, "call_bad");
    assert!(
        error.starts_with("ERROR: "),
        "unexpected tool result: {error}"
    );
    assert!(error.contains("no_such_tool"), "{error}");
}
