//! Node and task tables.

use std::collections::HashMap;
use std::fmt;

use dcn_base::constants::MAX_NODES;
use dcn_base::constants::MAX_TASKS;
use dcn_base::ids::NodeId;
use dcn_base::ids::TaskId;
use dcn_base::measures::NodeCount;
use dcn_base::measures::TaskCount;
use dcn_model::node::ComputeNode;
use dcn_model::node::NodeSnapshot;
use dcn_model::task::ComputeTask;
use dcn_model::task::TaskSnapshot;

use crate::error::StateError;

/// The raw tables that live behind the lock.
pub struct NetworkTables {
    pub nodes: HashMap<String, ComputeNode>,
    pub tasks: HashMap<String, ComputeTask>,
}

impl NetworkTables {
    pub fn new() -> NetworkTables {
        NetworkTables {
            nodes: HashMap::new(),
            tasks: HashMap::new(),
        }
    }

    pub fn insert_node(&mut self, node: ComputeNode) -> std::result::Result<(), StateError> {
        if self.nodes.len() >= MAX_NODES {
            return Err(StateError::NodeLimitReached {
                limit: NodeCount::new(MAX_NODES as u32),
            });
        }
        let key = node.node_id.as_text();
        self.nodes.insert(key, node);
        Ok(())
    }

    pub fn get_node(&self, node_id: &NodeId) -> Option<&ComputeNode> {
        self.nodes.get(node_id.as_text().as_str())
    }

    pub fn get_node_mut(&mut self, node_id: &NodeId) -> Option<&mut ComputeNode> {
        self.nodes.get_mut(node_id.as_text().as_str())
    }

    pub fn remove_node(&mut self, node_id: &NodeId) {
        self.nodes.remove(node_id.as_text().as_str());
    }

    pub fn nodes_snapshot(&self) -> NodeSnapshot {
        let mut nodes: Vec<ComputeNode> = self.nodes.values().cloned().collect();
        nodes.sort_by(|left, right| left.node_id.cmp(&right.node_id));
        NodeSnapshot { nodes }
    }

    pub fn insert_task(&mut self, task: ComputeTask) -> std::result::Result<(), StateError> {
        if self.tasks.len() >= MAX_TASKS {
            return Err(StateError::TaskLimitReached {
                limit: TaskCount::new(MAX_TASKS as u32),
            });
        }
        let key = task.id.as_text();
        self.tasks.insert(key, task);
        Ok(())
    }

    pub fn get_task(&self, task_id: &TaskId) -> Option<&ComputeTask> {
        self.tasks.get(task_id.as_text().as_str())
    }

    pub fn get_task_mut(&mut self, task_id: &TaskId) -> Option<&mut ComputeTask> {
        self.tasks.get_mut(task_id.as_text().as_str())
    }

    pub fn remove_task(&mut self, task_id: &TaskId) {
        self.tasks.remove(task_id.as_text().as_str());
    }

    pub fn tasks_snapshot(&self) -> TaskSnapshot {
        let mut tasks: Vec<ComputeTask> = self.tasks.values().cloned().collect();
        tasks.sort_by(|left, right| left.id.cmp(&right.id));
        TaskSnapshot { tasks }
    }
}

impl fmt::Debug for NetworkTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkTables")
            .field("nodes", &self.nodes.len())
            .field("tasks", &self.tasks.len())
            .finish()
    }
}

impl Clone for NetworkTables {
    fn clone(&self) -> Self {
        NetworkTables {
            nodes: self.nodes.clone(),
            tasks: self.tasks.clone(),
        }
    }
}

impl PartialEq for NetworkTables {
    fn eq(&self, other: &Self) -> bool {
        self.nodes == other.nodes && self.tasks == other.tasks
    }
}

impl Eq for NetworkTables {}

impl std::hash::Hash for NetworkTables {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut node_keys: Vec<&String> = self.nodes.keys().collect();
        node_keys.sort();
        for key in node_keys.iter() {
            key.hash(state);
            if let Some(value) = self.nodes.get(*key) {
                value.hash(state);
            }
        }
        let mut task_keys: Vec<&String> = self.tasks.keys().collect();
        task_keys.sort();
        for key in task_keys.iter() {
            key.hash(state);
            if let Some(value) = self.tasks.get(*key) {
                value.hash(state);
            }
        }
    }
}

impl Default for NetworkTables {
    fn default() -> Self {
        NetworkTables::new()
    }
}
