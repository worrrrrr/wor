use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use wor_agent::coding::CodingAgent;
use wor_agent::permission::PermissionMode;
use wor_agent::session::{Session, SessionEvent};
use wor_client::{ChatClient, ChatMessage, ChatResponse};
use wor_core::ToolSpec;

struct DoneClient {
    seen: Mutex<Vec<String>>,
}

impl ChatClient for DoneClient {
    fn complete(&self, messages: &[ChatMessage]) -> anyhow::Result<String> {
        self.seen
            .lock()
            .unwrap()
            .push(messages.last().map(|m| m.content.clone()).unwrap_or_default());
        Ok("done".to_string())
    }

    fn complete_with_tools(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolSpec],
    ) -> anyhow::Result<ChatResponse> {
        Ok(ChatResponse { content: "done".into(), tool_calls: vec![] })
    }
}

fn workspace(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn session_logs_events_and_resumes_history() {
    let dir = workspace("session-resume");
    let session_path = dir.join("session.jsonl");
    let client = Arc::new(DoneClient { seen: Mutex::new(Vec::new()) });
    let mut agent = CodingAgent::new(
        dir.clone(),
        client,
        PermissionMode::ReadOnly,
        None,
        4,
    )
    .unwrap()
    .with_session(Session::new(&session_path));

    agent.run_task("first task").unwrap();
    let events = Session::new(&session_path).load().unwrap();
    assert!(matches!(events.first(), Some(SessionEvent::Task { .. })));
    assert!(matches!(events.last(), Some(SessionEvent::Answer { .. })));

    let client2 = Arc::new(DoneClient { seen: Mutex::new(Vec::new()) });
    let mut resumed = CodingAgent::new(dir, client2, PermissionMode::ReadOnly, None, 4)
        .unwrap()
        .with_session(Session::new(&session_path));
    let turns = resumed.resume().unwrap();
    assert_eq!(turns, 1);
    assert_eq!(resumed.history_len(), 2);
}
