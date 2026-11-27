//! Metrics failures.

use std::fmt;

/// What can go wrong while sampling metrics.
pub enum MetricsError {
    /// No live nodes to aggregate over.
    NoLiveData,
    /// A node id was not found.
    UnknownNode { node_id: String },
}

impl MetricsError {
    pub fn message(&self) -> String {
        match self {
            MetricsError::NoLiveData => String::from("no live nodes to aggregate"),
            MetricsError::UnknownNode { node_id } => {
                format!("no metrics for node {}", node_id)
            }
        }
    }
}

impl fmt::Debug for MetricsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MetricsError({:?})", self.message())
    }
}

impl fmt::Display for MetricsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for MetricsError {
    fn clone(&self) -> Self {
        match self {
            MetricsError::NoLiveData => MetricsError::NoLiveData,
            MetricsError::UnknownNode { node_id } => MetricsError::UnknownNode {
                node_id: node_id.clone(),
            },
        }
    }
}

impl PartialEq for MetricsError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for MetricsError {}

impl std::hash::Hash for MetricsError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for MetricsError {
    fn default() -> Self {
        MetricsError::NoLiveData
    }
}

impl std::error::Error for MetricsError {}
