//! Node roles and the process role selected on the command line.

use std::fmt;

/// The role a node plays inside the cluster.
pub enum NodeRole {
    Coordinator,
    Worker,
}

impl NodeRole {
    pub fn as_label(self) -> &'static str {
        match self {
            NodeRole::Coordinator => "coordinator",
            NodeRole::Worker => "worker",
        }
    }
}

impl fmt::Debug for NodeRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeRole::{}", self.as_label())
    }
}

impl fmt::Display for NodeRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_label())
    }
}

impl Clone for NodeRole {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for NodeRole {}

impl PartialEq for NodeRole {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for NodeRole {}

impl std::hash::Hash for NodeRole {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for NodeRole {
    fn default() -> Self {
        NodeRole::Coordinator
    }
}

/// Which side of the program `dcn <role>` asked for.
pub enum ProcessRole {
    Coordinator,
    Worker,
    Admin,
}

impl ProcessRole {
    pub fn as_label(self) -> &'static str {
        match self {
            ProcessRole::Coordinator => "coordinator",
            ProcessRole::Worker => "worker",
            ProcessRole::Admin => "admin",
        }
    }

    /// Parses the first command line argument. `coordinator` and `worker` are
    /// accepted as the Zig CLI accepted them, minus the `--coordinator` spelling
    /// it also tolerated.
    pub fn parse(text: &str) -> std::result::Result<ProcessRole, RoleParseError> {
        match text {
            "coordinator" => Ok(ProcessRole::Coordinator),
            "worker" => Ok(ProcessRole::Worker),
            "admin" => Ok(ProcessRole::Admin),
            other => Err(RoleParseError::UnknownRole {
                text: other.to_string(),
            }),
        }
    }

    pub fn node_role(self) -> Option<NodeRole> {
        match self {
            ProcessRole::Coordinator => Some(NodeRole::Coordinator),
            ProcessRole::Worker => Some(NodeRole::Worker),
            ProcessRole::Admin => None,
        }
    }
}

impl fmt::Debug for ProcessRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProcessRole::{}", self.as_label())
    }
}

impl fmt::Display for ProcessRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_label())
    }
}

impl Clone for ProcessRole {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for ProcessRole {}

impl PartialEq for ProcessRole {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for ProcessRole {}

impl std::hash::Hash for ProcessRole {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for ProcessRole {
    fn default() -> Self {
        ProcessRole::Coordinator
    }
}

/// A command line role the program does not know.
pub enum RoleParseError {
    UnknownRole { text: String },
}

impl RoleParseError {
    pub fn message(&self) -> String {
        match self {
            RoleParseError::UnknownRole { text } => format!("unknown role: {}", text),
        }
    }
}

impl fmt::Debug for RoleParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RoleParseError::UnknownRole({:?})", self.message())
    }
}

impl Clone for RoleParseError {
    fn clone(&self) -> Self {
        match self {
            RoleParseError::UnknownRole { text } => RoleParseError::UnknownRole {
                text: text.clone(),
            },
        }
    }
}

impl PartialEq for RoleParseError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                RoleParseError::UnknownRole { text: left },
                RoleParseError::UnknownRole { text: right },
            ) => left == right,
        }
    }
}

impl Eq for RoleParseError {}

impl std::hash::Hash for RoleParseError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            RoleParseError::UnknownRole { text } => {
                0u8.hash(state);
                text.hash(state);
            }
        }
    }
}

impl Default for RoleParseError {
    fn default() -> Self {
        RoleParseError::UnknownRole {
            text: String::new(),
        }
    }
}

impl fmt::Display for RoleParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for RoleParseError {}

#[cfg(test)]
mod tests {
    use super::NodeRole;
    use super::ProcessRole;
    use super::RoleParseError;

    #[test]
    fn process_roles_parse_from_argv() {
        assert_eq!(ProcessRole::parse("coordinator"), Ok(ProcessRole::Coordinator));
        assert_eq!(ProcessRole::parse("worker"), Ok(ProcessRole::Worker));
        assert_eq!(ProcessRole::parse("admin"), Ok(ProcessRole::Admin));
        assert_eq!(
            ProcessRole::parse("nonsense"),
            Err(RoleParseError::UnknownRole {
                text: String::from("nonsense")
            })
        );
    }

    #[test]
    fn only_cluster_roles_map_to_a_node_role() {
        assert_eq!(
            ProcessRole::Coordinator.node_role(),
            Some(NodeRole::Coordinator)
        );
        assert_eq!(ProcessRole::Worker.node_role(), Some(NodeRole::Worker));
        assert_eq!(ProcessRole::Admin.node_role(), None);
    }
}
