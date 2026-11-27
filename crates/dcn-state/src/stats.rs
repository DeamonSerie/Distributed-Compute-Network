//! Cluster aggregates.

use std::fmt;

use dcn_base::measures::NodeCount;
use dcn_base::measures::TaskCount;

use dcn_model::metrics::SystemMetrics;
use dcn_model::node::NodeSnapshot;
use dcn_model::task::TaskSnapshot;

/// Aggregate statistics the admin/status surface cares about.
pub struct ClusterStats {
    pub nodes_total: NodeCount,
    pub nodes_alive: NodeCount,
    pub tasks_total: TaskCount,
    pub tasks_active: TaskCount,
    pub network_metrics: SystemMetrics,
}

impl ClusterStats {
    pub fn new(
        nodes: &NodeSnapshot,
        tasks: &TaskSnapshot,
        network_metrics: SystemMetrics,
    ) -> ClusterStats {
        ClusterStats {
            nodes_total: NodeCount::new(nodes.len() as u32),
            nodes_alive: NodeCount::new(nodes.alive_count() as u32),
            tasks_total: TaskCount::new(tasks.len() as u32),
            tasks_active: TaskCount::new(tasks.active_count() as u32),
            network_metrics,
        }
    }
}

impl fmt::Debug for ClusterStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClusterStats")
            .field("nodes_total", &self.nodes_total)
            .field("nodes_alive", &self.nodes_alive)
            .field("tasks_total", &self.tasks_total)
            .field("tasks_active", &self.tasks_active)
            .field("network_metrics", &self.network_metrics)
            .finish()
    }
}

impl Clone for ClusterStats {
    fn clone(&self) -> Self {
        ClusterStats {
            nodes_total: self.nodes_total,
            nodes_alive: self.nodes_alive,
            tasks_total: self.tasks_total,
            tasks_active: self.tasks_active,
            network_metrics: self.network_metrics.clone(),
        }
    }
}

impl PartialEq for ClusterStats {
    fn eq(&self, other: &Self) -> bool {
        self.nodes_total == other.nodes_total
            && self.nodes_alive == other.nodes_alive
            && self.tasks_total == other.tasks_total
            && self.tasks_active == other.tasks_active
            && self.network_metrics == other.network_metrics
    }
}

impl Eq for ClusterStats {}

impl std::hash::Hash for ClusterStats {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.nodes_total.hash(state);
        self.nodes_alive.hash(state);
        self.tasks_total.hash(state);
        self.tasks_active.hash(state);
        self.network_metrics.hash(state);
    }
}

impl Default for ClusterStats {
    fn default() -> Self {
        ClusterStats {
            nodes_total: NodeCount::default(),
            nodes_alive: NodeCount::default(),
            tasks_total: TaskCount::default(),
            tasks_active: TaskCount::default(),
            network_metrics: SystemMetrics::default(),
        }
    }
}
