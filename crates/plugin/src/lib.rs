//! Tool registry + built-in tools. Every tool returns a real result or an error.

pub mod coding;
pub mod lsp;
pub mod mcp;
pub mod tools;

use std::collections::BTreeMap;

use anyhow::{Result, bail};
use wor_core::Tool;

pub struct ToolRegistry {
    tools: BTreeMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }

    pub fn names(&self) -> Vec<&str> {
        self.tools.keys().map(|s| s.as_str()).collect()
    }

    pub fn list(&self) -> Vec<(String, String)> {
        self.tools
            .values()
            .map(|t| (t.name().to_string(), t.description().to_string()))
            .collect()
    }

    pub fn specs(&self) -> Vec<wor_core::ToolSpec> {
        self.tools
            .values()
            .map(|tool| {
                let mut spec = wor_core::ToolSpec::string_arg(tool.name(), tool.description());
                if let Some(parameters) = tool.parameters() {
                    spec.parameters = parameters;
                }
                spec
            })
            .collect()
    }

    pub fn call(&self, name: &str, args: &str) -> Result<String> {
        match self.tools.get(name) {
            Some(tool) => tool.call(args),
            None => bail!(
                "unknown tool '{name}'; available: {}",
                self.names().join(", ")
            ),
        }
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
