//! Tool authorization and execution boundary.
//!
//! Tools are denied unless the policy explicitly allows them. The executor is
//! supplied by the caller so that no tool implementation is tied to a UI.

use wor_command::{ToolDefinition, ToolRegistry};
use wor_security::{Permission, ToolPolicy};

use crate::{AppError, Workbench};

/// Bound resources for one tool-enabled agent run.
///
/// The registry supplies tool metadata, the policy decides access, and the
/// executor performs the call. Denied tools never reach the executor.
pub struct ToolRuntime<'a> {
    pub policy: &'a ToolPolicy,
    pub registry: &'a ToolRegistry,
    pub executor: &'a mut dyn FnMut(&ToolDefinition, &str) -> Result<String, String>,
}

impl Workbench {
    /// Tools from `registry` that `policy` currently allows.
    pub fn authorized_tools(
        &self,
        policy: &ToolPolicy,
        registry: &ToolRegistry,
    ) -> Vec<ToolDefinition> {
        registry
            .list()
            .iter()
            .filter(|tool| policy.decide(&tool.name) == Permission::Allow)
            .cloned()
            .collect()
    }

    /// Check the policy before handing a tool invocation to `executor`.
    pub fn execute_tool(
        &self,
        policy: &ToolPolicy,
        registry: &ToolRegistry,
        name: &str,
        input: &str,
        executor: &mut dyn FnMut(&ToolDefinition, &str) -> Result<String, String>,
    ) -> Result<String, AppError> {
        let Some(tool) = registry.get(name) else {
            return Err(AppError::Tool(format!("unknown tool `{name}`")));
        };
        match policy.decide(name) {
            Permission::Deny => Err(AppError::PermissionDenied {
                tool: name.to_string(),
            }),
            Permission::Allow => executor(tool, input).map_err(AppError::Tool),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> ToolRegistry {
        let mut registry = ToolRegistry::new();
        registry
            .register(ToolDefinition::new("calculator", "Evaluate an expression"))
            .unwrap();
        registry
            .register(ToolDefinition::new("shell", "Run a shell command"))
            .unwrap();
        registry
    }

    #[test]
    fn denied_tools_never_reach_the_executor() {
        let workbench = Workbench::in_memory().unwrap();
        let registry = registry();
        let policy = ToolPolicy::deny_all();
        let mut calls = 0;

        let error = workbench
            .execute_tool(&policy, &registry, "shell", "echo hi", &mut |_, _| {
                calls += 1;
                Ok("ran".into())
            })
            .unwrap_err();

        assert!(matches!(
            error,
            AppError::PermissionDenied { tool } if tool == "shell"
        ));
        assert_eq!(calls, 0);
    }

    #[test]
    fn allowed_tools_execute_once() {
        let workbench = Workbench::in_memory().unwrap();
        let registry = registry();
        let policy = ToolPolicy::deny_all().allow("calculator");
        let mut calls = 0;

        let output = workbench
            .execute_tool(
                &policy,
                &registry,
                "calculator",
                "2+2",
                &mut |tool, input| {
                    calls += 1;
                    Ok(format!("{}:{}", tool.name, input))
                },
            )
            .unwrap();

        assert_eq!(output, "calculator:2+2");
        assert_eq!(calls, 1);
    }

    #[test]
    fn unknown_tools_are_reported_without_execution() {
        let workbench = Workbench::in_memory().unwrap();
        let registry = registry();
        let policy = ToolPolicy::deny_all().allow("missing");
        let mut calls = 0;

        let error = workbench
            .execute_tool(&policy, &registry, "missing", "", &mut |_, _| {
                calls += 1;
                Ok(String::new())
            })
            .unwrap_err();

        assert!(matches!(error, AppError::Tool(message) if message.contains("missing")));
        assert_eq!(calls, 0);
    }

    #[test]
    fn authorized_tools_filters_the_registry() {
        let workbench = Workbench::in_memory().unwrap();
        let registry = registry();
        let policy = ToolPolicy::deny_all().allow("calculator");

        let names: Vec<String> = workbench
            .authorized_tools(&policy, &registry)
            .into_iter()
            .map(|tool| tool.name)
            .collect();

        assert_eq!(names, vec!["calculator"]);
    }

    struct ToolCallingProvider {
        turns: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl crate::ChatProvider for ToolCallingProvider {
        fn name(&self) -> &'static str {
            "scripted"
        }

        fn stream(
            &self,
            request: &crate::ChatRequest,
            emit: &mut dyn FnMut(crate::ProviderEvent) -> bool,
        ) -> Result<(), crate::ProviderError> {
            use crate::{ProviderEvent, ToolCall};
            let turn = self.turns.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if turn == 0 {
                assert!(request.tools.iter().any(|tool| tool.name == "echo"));
                if !emit(ProviderEvent::ToolCalls(vec![ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    arguments: "{\"text\":\"hi\"}".into(),
                }])) {
                    return Err(crate::ProviderError::Cancelled);
                }
            } else {
                assert!(request.messages.iter().any(|message| {
                    message.role == wor_models::Role::Tool
                        && message.tool_call_id.as_deref() == Some("call_1")
                }));
                if !emit(ProviderEvent::Completed("final answer".into())) {
                    return Err(crate::ProviderError::Cancelled);
                }
            }
            Ok(())
        }
    }

    fn tool_definition() -> ToolDefinition {
        ToolDefinition::new("echo", "Echo text back")
    }

    #[test]
    fn executes_allowed_tool_calls_and_returns_the_final_answer() {
        use std::sync::{Arc, Mutex, atomic::AtomicUsize};

        let workbench = Workbench::in_memory().unwrap();
        let agent = workbench.create_agent("Agent", "").unwrap();
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, wor_models::Role::User, "use echo")
            .unwrap();

        let mut registry = ToolRegistry::new();
        registry.register(tool_definition()).unwrap();
        let policy = ToolPolicy::deny_all().allow("echo");
        let turns = Arc::new(AtomicUsize::new(0));
        let provider = ToolCallingProvider {
            turns: Arc::clone(&turns),
        };
        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen_by_executor = Arc::clone(&seen);
        let mut executor = move |_: &ToolDefinition, arguments: &str| {
            seen_by_executor.lock().unwrap().push(arguments.to_string());
            Ok("echoed".to_string())
        };
        let tools = vec![crate::ToolSpec {
            name: "echo".into(),
            description: "Echo text back".into(),
            parameters: serde_json::json!({"type": "object"}),
        }];
        let mut runtime = ToolRuntime {
            policy: &policy,
            registry: &registry,
            executor: &mut executor,
        };

        let reply = workbench
            .run_agent_with_tools(agent.id, conversation.id, &provider, &tools, &mut runtime)
            .unwrap();

        assert_eq!(reply.content, "final answer");
        assert_eq!(turns.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(
            seen.lock().unwrap().as_slice(),
            ["{\"text\":\"hi\"}".to_string()]
        );
    }

    #[test]
    fn denied_tool_calls_never_reach_the_executor() {
        use std::sync::{Arc, atomic::AtomicUsize};

        let workbench = Workbench::in_memory().unwrap();
        let agent = workbench.create_agent("Agent", "").unwrap();
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, wor_models::Role::User, "use echo")
            .unwrap();

        let mut registry = ToolRegistry::new();
        registry.register(tool_definition()).unwrap();
        let policy = ToolPolicy::deny_all();
        let provider = ToolCallingProvider {
            turns: Arc::new(AtomicUsize::new(0)),
        };
        let mut calls = 0;
        let mut executor = |_: &ToolDefinition, _: &str| {
            calls += 1;
            Ok(String::new())
        };
        let mut runtime = ToolRuntime {
            policy: &policy,
            registry: &registry,
            executor: &mut executor,
        };
        let tools = vec![crate::ToolSpec {
            name: "echo".into(),
            description: "Echo text back".into(),
            parameters: serde_json::json!({"type": "object"}),
        }];

        let error = workbench
            .run_agent_with_tools(agent.id, conversation.id, &provider, &tools, &mut runtime)
            .unwrap_err();

        assert!(matches!(
            error,
            AppError::PermissionDenied { tool } if tool == "echo"
        ));
        assert_eq!(calls, 0);
    }
}
