//! Security policies and permission checks.
//!
//! Policies are deny-by-default: a tool must be explicitly allowed before the
//! application will execute it.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

/// The outcome of a policy decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Allow,
    Deny,
}

/// Allow-list policy for tool execution.
///
/// An empty policy denies everything, which is the safe default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolPolicy {
    allowed: BTreeSet<String>,
}

impl ToolPolicy {
    /// Create a policy that denies every tool.
    pub fn deny_all() -> Self {
        Self::default()
    }

    /// Allow one tool and return the updated policy.
    pub fn allow(mut self, tool: impl Into<String>) -> Self {
        self.allowed.insert(tool.into());
        self
    }

    /// Decide whether `tool` may run.
    pub fn decide(&self, tool: &str) -> Permission {
        if self.allowed.contains(tool) {
            Permission::Allow
        } else {
            Permission::Deny
        }
    }

    /// Names currently allowed, in sorted order.
    pub fn allowed_tools(&self) -> impl Iterator<Item = &str> {
        self.allowed.iter().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_policy_denies_everything() {
        let policy = ToolPolicy::deny_all();
        assert_eq!(policy.decide("calculator"), Permission::Deny);
        assert_eq!(policy.allowed_tools().count(), 0);
    }

    #[test]
    fn allowed_tools_pass_and_others_are_denied() {
        let policy = ToolPolicy::deny_all().allow("calculator");
        assert_eq!(policy.decide("calculator"), Permission::Allow);
        assert_eq!(policy.decide("shell"), Permission::Deny);
        assert_eq!(
            policy.allowed_tools().collect::<Vec<_>>(),
            vec!["calculator"]
        );
    }
}
