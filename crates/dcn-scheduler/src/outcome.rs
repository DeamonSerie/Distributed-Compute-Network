//! Scheduling decisions.

use std::fmt;

use dcn_base::ids::NodeId;
use dcn_base::ids::TaskId;

/// One placement decision: send this task to that node.
pub struct TaskPlacement {
    pub task_id: TaskId,
    pub node_id: NodeId,
}

impl TaskPlacement {
    pub fn new(task_id: TaskId, node_id: NodeId) -> TaskPlacement {
        TaskPlacement { task_id, node_id }
    }
}

impl fmt::Debug for TaskPlacement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskPlacement")
            .field("task_id", &self.task_id)
            .field("node_id", &self.node_id)
            .finish()
    }
}

impl Clone for TaskPlacement {
    fn clone(&self) -> Self {
        TaskPlacement {
            task_id: self.task_id.clone(),
            node_id: self.node_id.clone(),
        }
    }
}

impl PartialEq for TaskPlacement {
    fn eq(&self, other: &Self) -> bool {
        self.task_id == other.task_id && self.node_id == other.node_id
    }
}

impl Eq for TaskPlacement {}

impl std::hash::Hash for TaskPlacement {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.task_id.hash(state);
        self.node_id.hash(state);
    }
}

impl Default for TaskPlacement {
    fn default() -> Self {
        TaskPlacement {
            task_id: TaskId::default(),
            node_id: NodeId::default(),
        }
    }
}

/// A batch of placement decisions, sorted by task id for reproducibility.
pub struct TaskPlacementList {
    pub placements: Vec<TaskPlacement>,
}

impl TaskPlacementList {
    pub fn empty() -> TaskPlacementList {
        TaskPlacementList {
            placements: Vec::new(),
        }
    }

    pub fn from_placements(mut placements: Vec<TaskPlacement>) -> TaskPlacementList {
        placements.sort_by(|left, right| left.task_id.cmp(&right.task_id));
        TaskPlacementList { placements }
    }

    pub fn push(&mut self, placement: TaskPlacement) {
        self.placements.push(placement);
    }

    pub fn len(&self) -> usize {
        self.placements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.placements.is_empty()
    }

    pub fn ids(&self) -> Vec<TaskId> {
        self.placements.iter().map(|p| p.task_id.clone()).collect()
    }
}

impl fmt::Debug for TaskPlacementList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.placements.iter()).finish()
    }
}

impl Clone for TaskPlacementList {
    fn clone(&self) -> Self {
        TaskPlacementList {
            placements: self.placements.clone(),
        }
    }
}

impl PartialEq for TaskPlacementList {
    fn eq(&self, other: &Self) -> bool {
        self.placements == other.placements
    }
}

impl Eq for TaskPlacementList {}

impl std::hash::Hash for TaskPlacementList {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.placements.hash(state);
    }
}

impl Default for TaskPlacementList {
    fn default() -> Self {
        TaskPlacementList::empty()
    }
}

/// A task that has exceeded its timeout.
pub struct TimedOutTask {
    pub task_id: TaskId,
    pub elapsed: dcn_base::measures::ElapsedMillis,
}

impl TimedOutTask {
    pub fn new(task_id: TaskId, elapsed: dcn_base::measures::ElapsedMillis) -> TimedOutTask {
        TimedOutTask { task_id, elapsed }
    }
}

impl fmt::Debug for TimedOutTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TimedOutTask")
            .field("task_id", &self.task_id)
            .field("elapsed", &self.elapsed)
            .finish()
    }
}

impl Clone for TimedOutTask {
    fn clone(&self) -> Self {
        TimedOutTask {
            task_id: self.task_id.clone(),
            elapsed: self.elapsed,
        }
    }
}

impl PartialEq for TimedOutTask {
    fn eq(&self, other: &Self) -> bool {
        self.task_id == other.task_id && self.elapsed == other.elapsed
    }
}

impl Eq for TimedOutTask {}

impl std::hash::Hash for TimedOutTask {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.task_id.hash(state);
        self.elapsed.hash(state);
    }
}

impl Default for TimedOutTask {
    fn default() -> Self {
        TimedOutTask {
            task_id: TaskId::default(),
            elapsed: dcn_base::measures::ElapsedMillis::default(),
        }
    }
}
