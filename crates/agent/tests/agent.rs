use std::path::PathBuf;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use wor_agent::{AgentConfig, PersonalAgent};
use wor_client::{ChatClient, ChatMessage};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../model/data")
        .join(name)
}

fn agent(name: &str) -> PersonalAgent {
    let notes = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-tmp")
        .join(name);
    let _ = std::fs::remove_file(&notes);
    PersonalAgent::new(AgentConfig {
        facts: data("facts.tsv"),
        sentences: data("sentences.tsv"),
        notes,
        user: "wor".into(),
        classifier: None,
        transcript: None,
        shell_root: None,
        code_root: None,
        api: None,
        client: None,
    })
    .unwrap()
}

#[test]
fn agent_handles_notes_calculator_astro_facts_and_unknown() {
    let mut a = agent("agent-flow.jsonl");

    assert!(
        a.respond("จำไว้ว่า drink = กาแฟดำ")
            .unwrap()
            .contains("จดแล้ว")
    );
    let recall = a.respond("จำอะไรเกี่ยวกับ drink").unwrap();
    assert!(recall.contains("กาแฟดำ"), "{recall}");

    assert_eq!(a.respond("/calc 1/3 + 1/6").unwrap(), "1/2");

    let astro = a.respond("/astro sun 3 21").unwrap();
    assert!(astro.contains("ราศีเมษ"), "{astro}");

    let fact = a.respond("/facts lookup capital ประเทศญี่ปุ่น").unwrap();
    assert_eq!(fact, "โตเกียว");

    let natural = a.respond("โตเกียวเป็นเมืองหลวงประเทศอะไร").unwrap();
    assert_eq!(natural, "ประเทศญี่ปุ่น");

    let unknown = a.respond("วันนี้อากาศเป็นอย่างไร").unwrap();
    assert!(unknown.contains("ไม่ทราบ"), "{unknown}");

    let tools = a.respond("/tools").unwrap();
    assert!(
        tools.contains("calc")
            && tools.contains("astro")
            && tools.contains("facts")
            && tools.contains("notes")
    );
}

#[test]
fn agent_transcript_is_written() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let transcript = dir.join("agent-transcript.jsonl");
    let _ = std::fs::remove_file(&transcript);
    let notes = dir.join("agent-transcript-notes.jsonl");
    let _ = std::fs::remove_file(&notes);

    let mut a = PersonalAgent::new(AgentConfig {
        facts: data("facts.tsv"),
        sentences: data("sentences.tsv"),
        notes,
        user: "wor".into(),
        classifier: None,
        transcript: Some(transcript.clone()),
        shell_root: None,
        code_root: None,
        api: None,
        client: None,
    })
    .unwrap();
    a.respond("/calc 2+2").unwrap();
    let text = std::fs::read_to_string(&transcript).unwrap();
    assert!(text.contains("2+2"));
    assert!(text.contains("4"));
    let _ = std::fs::remove_file(&transcript);
}

#[test]
fn shell_tool_is_opt_in_and_bounded() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp/shell-root");
    std::fs::create_dir_all(&dir).unwrap();
    let notes = dir.join("shell-notes.jsonl");
    let _ = std::fs::remove_file(&notes);
    let mut a = PersonalAgent::new(AgentConfig {
        facts: data("facts.tsv"),
        sentences: data("sentences.tsv"),
        notes,
        user: "wor".into(),
        classifier: None,
        transcript: None,
        shell_root: Some(dir),
        code_root: None,
        api: None,
        client: None,
    })
    .unwrap();
    let out = a.respond("/shell echo hello").unwrap();
    assert!(out.contains("hello"), "{out}");
}

struct ScriptedClient {
    replies: Mutex<VecDeque<String>>,
    seen: Mutex<Vec<String>>,
    systems: Mutex<Vec<String>>,
}

impl ChatClient for ScriptedClient {
    fn complete(&self, messages: &[ChatMessage]) -> anyhow::Result<String> {
        if let Some(first) = messages.first() {
            if first.role == "system" {
                self.systems.lock().unwrap().push(first.content.clone());
            }
        }
        self.seen.lock().unwrap().push(
            messages
                .last()
                .map(|m| m.content.clone())
                .unwrap_or_default(),
        );
        Ok(self
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| "no reply".to_string()))
    }
}

#[test]
fn api_brain_calls_tools_in_a_loop_and_feeds_results_back() {
    let client = Arc::new(ScriptedClient {
        replies: Mutex::new(VecDeque::from(vec![
            "TOOL calc 1/3 + 1/6".to_string(),
            "คำตอบคือ 1/2".to_string(),
        ])),
        seen: Mutex::new(Vec::new()),
        systems: Mutex::new(Vec::new()),
    });
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let notes = dir.join("agent-client-notes.jsonl");
    let _ = std::fs::remove_file(&notes);

    let mut a = PersonalAgent::new(AgentConfig {
        facts: data("facts.tsv"),
        sentences: data("sentences.tsv"),
        notes,
        user: "wor".into(),
        classifier: None,
        transcript: None,
        shell_root: None,
        code_root: None,
        api: None,
        client: Some(client.clone()),
    })
    .unwrap();

    let out = a.respond("ช่วยคิดโจทย์นี้ให้หน่อย").unwrap();
    assert_eq!(out, "คำตอบคือ 1/2");
    let seen = client.seen.lock().unwrap();
    assert!(
        seen.iter().any(|m| m.contains("TOOL_RESULT: 1/2")),
        "tool result was not fed back: {seen:?}"
    );
}

#[test]
fn api_prompt_includes_relevant_personal_notes() {
    let client = Arc::new(ScriptedClient {
        replies: Mutex::new(VecDeque::from(vec!["ok".to_string()])),
        seen: Mutex::new(Vec::new()),
        systems: Mutex::new(Vec::new()),
    });
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    let notes = dir.join("agent-memory-notes.jsonl");
    let _ = std::fs::remove_file(&notes);
    let mut a = PersonalAgent::new(AgentConfig {
        facts: data("facts.tsv"),
        sentences: data("sentences.tsv"),
        notes,
        user: "wor".into(),
        classifier: None,
        transcript: None,
        shell_root: None,
        code_root: None,
        api: None,
        client: Some(client.clone()),
    })
    .unwrap();
    a.respond("จำไว้ว่า drink = กาแฟดำ").unwrap();
    a.respond("drink คืออะไร").unwrap();
    let systems = client.systems.lock().unwrap();
    assert!(
        systems.iter().any(|s| s.contains("drink = กาแฟดำ")),
        "notes were not injected: {systems:?}"
    );
}
