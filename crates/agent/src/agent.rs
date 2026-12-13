//! The agent loop: ask the model, run the tools it asks for, ask again.
//!
//! The loop has exactly two normal exits: a plain assistant message, or
//! `max_steps` model calls. Tool failures are fed back to the model as `tool`
//! messages so it can recover; they do not abort the run.

use serde_json::{Value, from_str};

use crate::AgentError;
use crate::chat::{ChatMessage, ChatRequest, ChatResponse, Transport};
use crate::tool::ToolSet;

/// Result of one completed run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    /// The last assistant text produced.
    pub text: String,
    /// `true` when the run stopped because it reached `max_steps` instead of a
    /// plain answer.
    pub step_limit_hit: bool,
}

/// Binds a transport, a tool set, and the step budget for one run.
pub struct Agent<'a> {
    transport: &'a dyn Transport,
    tools: &'a ToolSet,
    model: String,
    max_steps: usize,
}

impl<'a> Agent<'a> {
    /// Build an agent. `max_steps` counts model calls, not tool calls.
    pub fn new(
        transport: &'a dyn Transport,
        tools: &'a ToolSet,
        model: impl Into<String>,
        max_steps: usize,
    ) -> Result<Self, AgentError> {
        if max_steps == 0 {
            return Err(AgentError::Configuration(
                "max steps must be at least 1".into(),
            ));
        }
        Ok(Self {
            transport,
            tools,
            model: model.into(),
            max_steps,
        })
    }

    /// Step budget for this run.
    pub fn max_steps(&self) -> usize {
        self.max_steps
    }

    /// Run `task` with `system_prompt` in front of the conversation.
    pub async fn run(&self, system_prompt: &str, task: &str) -> Result<RunOutcome, AgentError> {
        let mut messages = vec![ChatMessage::system(system_prompt), ChatMessage::user(task)];
        let mut last_text = String::new();

        for _ in 0..self.max_steps {
            let request = ChatRequest {
                model: self.model.clone(),
                messages: messages.clone(),
                tools: self.tools.specs(),
            };
            let ChatResponse {
                content,
                tool_calls,
            } = self.transport.complete(&request).await?;

            if let Some(text) = content.as_ref().filter(|text| !text.trim().is_empty()) {
                last_text = text.clone();
            }

            if tool_calls.is_empty() {
                return Ok(RunOutcome {
                    text: last_text,
                    step_limit_hit: false,
                });
            }

            messages.push(ChatMessage::assistant_tool_calls(
                content,
                tool_calls.clone(),
            ));
            for call in tool_calls {
                let result = match from_str::<Value>(&call.arguments) {
                    Ok(args) => self.tools.run(&call.name, args).await,
                    Err(error) => Err(AgentError::Input(format!(
                        "arguments for `{}` are not valid JSON: {error}",
                        call.name
                    ))),
                };
                let text = match result {
                    Ok(text) => text,
                    Err(error) => format!("error: {error}"),
                };
                messages.push(ChatMessage::tool(call.id, text));
            }
        }

        Ok(RunOutcome {
            text: last_text,
            step_limit_hit: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::{BoxFuture, ToolCall};
    use crate::tool::Tool;
    use serde_json::{Value, json};
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    /// Hands out canned replies in order and records every request.
    #[derive(Default)]
    struct ScriptedTransport {
        replies: Mutex<VecDeque<ChatResponse>>,
        requests: Mutex<Vec<ChatRequest>>,
    }

    impl ScriptedTransport {
        fn new(replies: impl IntoIterator<Item = ChatResponse>) -> Self {
            Self {
                replies: Mutex::new(replies.into_iter().collect()),
                requests: Mutex::new(Vec::new()),
            }
        }

        fn requests(&self) -> Vec<ChatRequest> {
            self.requests.lock().unwrap().clone()
        }
    }

    impl Transport for ScriptedTransport {
        fn complete<'a>(
            &'a self,
            request: &'a ChatRequest,
        ) -> BoxFuture<'a, Result<ChatResponse, AgentError>> {
            self.requests.lock().unwrap().push(request.clone());
            let reply = self
                .replies
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| ChatResponse::text("script exhausted"));
            Box::pin(async move { Ok(reply) })
        }
    }

    /// Records the arguments it was called with and returns a fixed string.
    struct EchoTool {
        seen: Arc<Mutex<Vec<Value>>>,
    }

    impl Tool for EchoTool {
        fn name(&self) -> &str {
            "echo"
        }

        fn description(&self) -> &str {
            "Echo the text argument back."
        }

        fn parameters(&self) -> Value {
            json!({
                "type": "object",
                "properties": {"text": {"type": "string"}},
                "required": ["text"]
            })
        }

        fn run<'a>(&'a self, args: Value) -> BoxFuture<'a, Result<String, AgentError>> {
            self.seen.lock().unwrap().push(args.clone());
            let text = args
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            Box::pin(async move { Ok(format!("echoed: {text}")) })
        }
    }

    fn echo_set() -> (ToolSet, Arc<Mutex<Vec<Value>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let mut set = ToolSet::new();
        set.register(EchoTool { seen: seen.clone() });
        (set, seen)
    }

    fn call() -> ChatResponse {
        ChatResponse {
            content: None,
            tool_calls: vec![ToolCall {
                id: "call_1".into(),
                name: "echo".into(),
                arguments: "{\"text\":\"hi\"}".into(),
            }],
        }
    }

    #[tokio::test]
    async fn runs_one_tool_call_then_returns_the_final_answer() {
        let transport = ScriptedTransport::new([call(), ChatResponse::text("final answer")]);
        let (tools, seen) = echo_set();
        let agent = Agent::new(&transport, &tools, "test-model", 4).unwrap();

        let outcome = agent.run("be helpful", "say hi").await.unwrap();

        assert_eq!(
            outcome,
            RunOutcome {
                text: "final answer".into(),
                step_limit_hit: false,
            }
        );
        assert_eq!(*seen.lock().unwrap(), vec![json!({"text": "hi"})]);

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].model, "test-model");
        assert_eq!(requests[0].messages[0].role, crate::chat::Role::System);
        assert_eq!(requests[0].messages[1].role, crate::chat::Role::User);
        assert_eq!(requests[0].tools.len(), 1);
        // The second call replays the assistant request and the tool result.
        let roles: Vec<_> = requests[1]
            .messages
            .iter()
            .map(|message| message.role)
            .collect();
        assert_eq!(
            roles,
            vec![
                crate::chat::Role::System,
                crate::chat::Role::User,
                crate::chat::Role::Assistant,
                crate::chat::Role::Tool,
            ]
        );
        assert_eq!(
            requests[1].messages[3].tool_call_id.as_deref(),
            Some("call_1")
        );
        assert_eq!(
            requests[1].messages[3].content.as_deref(),
            Some("echoed: hi")
        );
    }

    #[tokio::test]
    async fn stops_at_the_step_limit_and_flags_it() {
        let transport = ScriptedTransport::new([call(), call(), call()]);
        let (tools, _) = echo_set();
        let agent = Agent::new(&transport, &tools, "test-model", 2).unwrap();

        let outcome = agent.run("sys", "loop").await.unwrap();

        assert!(outcome.step_limit_hit);
        assert_eq!(outcome.text, "");
        assert_eq!(transport.requests().len(), 2);
        assert_eq!(agent.max_steps(), 2);
    }

    #[tokio::test]
    async fn tool_failures_are_fed_back_instead_of_aborting() {
        let transport = ScriptedTransport::new([
            ChatResponse {
                content: Some("trying".into()),
                tool_calls: vec![ToolCall {
                    id: "call_2".into(),
                    name: "missing".into(),
                    arguments: "{}".into(),
                }],
            },
            ChatResponse::text("recovered"),
        ]);
        let (tools, _) = echo_set();
        let agent = Agent::new(&transport, &tools, "m", 3).unwrap();

        let outcome = agent.run("sys", "task").await.unwrap();

        assert_eq!(outcome.text, "recovered");
        let requests = transport.requests();
        let tool_reply = &requests[1].messages[3];
        assert!(
            tool_reply
                .content
                .as_deref()
                .unwrap_or_default()
                .contains("unknown tool")
        );
    }

    #[tokio::test]
    async fn a_plain_first_answer_needs_one_call() {
        let transport = ScriptedTransport::new([ChatResponse::text("hi")]);
        let tools = ToolSet::new();
        let agent = Agent::new(&transport, &tools, "m", 16).unwrap();

        let outcome = agent.run("sys", "say hi").await.unwrap();

        assert_eq!(outcome.text, "hi");
        assert!(!outcome.step_limit_hit);
        assert_eq!(transport.requests().len(), 1);
    }

    #[test]
    fn zero_steps_is_rejected() {
        let transport = ScriptedTransport::default();
        let tools = ToolSet::new();
        let error = match Agent::new(&transport, &tools, "m", 0) {
            Ok(_) => panic!("zero steps must be rejected"),
            Err(error) => error,
        };
        assert!(matches!(error, AgentError::Configuration(_)));
    }

    // Keeps the fake tool's advertised contract stable for the loop tests.
    #[test]
    fn echo_tool_contract_is_stable() {
        let tool = EchoTool {
            seen: Arc::new(Mutex::new(Vec::new())),
        };
        assert_eq!(tool.name(), "echo");
        assert_eq!(tool.parameters()["type"], json!("object"));
    }
}
