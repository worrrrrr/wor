//! Structured command definitions and command execution.
//!
//! This crate owns the metadata for tools the agent may call. Policy decisions
//! and actual execution belong to `wor-security` and `wor-app`.

#![forbid(unsafe_code)]

/// Metadata for one callable tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
}

impl ToolDefinition {
    /// Build a tool definition.
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }
}

/// Failure while registering tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// The name was empty or whitespace.
    EmptyName,
    /// Another tool already uses this name.
    DuplicateName(String),
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyName => write!(f, "tool name must not be empty"),
            Self::DuplicateName(name) => write!(f, "tool `{name}` is already registered"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// Registry of tools available to the agent.
#[derive(Debug, Clone, Default)]
pub struct ToolRegistry {
    tools: Vec<ToolDefinition>,
}

impl ToolRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a tool, rejecting empty or duplicate names.
    pub fn register(&mut self, tool: ToolDefinition) -> Result<(), RegistryError> {
        let name = tool.name.trim();
        if name.is_empty() {
            return Err(RegistryError::EmptyName);
        }
        if self.tools.iter().any(|existing| existing.name == name) {
            return Err(RegistryError::DuplicateName(name.to_string()));
        }
        self.tools.push(ToolDefinition {
            name: name.to_string(),
            description: tool.description,
        });
        Ok(())
    }

    /// Look up a tool by name.
    pub fn get(&self, name: &str) -> Option<&ToolDefinition> {
        self.tools.iter().find(|tool| tool.name == name)
    }

    /// All registered tools in registration order.
    pub fn list(&self) -> &[ToolDefinition] {
        &self.tools
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_looks_up_tools() {
        let mut registry = ToolRegistry::new();
        registry
            .register(ToolDefinition::new("calculator", "Evaluate an expression"))
            .unwrap();
        assert_eq!(
            registry.get("calculator").unwrap().description,
            "Evaluate an expression"
        );
        assert!(registry.get("missing").is_none());
        assert_eq!(registry.list().len(), 1);
    }

    #[test]
    fn rejects_empty_and_duplicate_tool_names() {
        let mut registry = ToolRegistry::new();
        assert_eq!(
            registry.register(ToolDefinition::new("  ", "")),
            Err(RegistryError::EmptyName)
        );
        registry
            .register(ToolDefinition::new("calculator", ""))
            .unwrap();
        assert_eq!(
            registry.register(ToolDefinition::new("calculator", "again")),
            Err(RegistryError::DuplicateName("calculator".into()))
        );
    }
}
