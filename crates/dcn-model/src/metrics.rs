//! Live measurements reported by a worker's heartbeat.

use std::fmt;

use dcn_base::ids::NodeId;
use dcn_base::measures::ActiveTaskCount;
use dcn_base::measures::BandwidthKilobitsPerSecond;
use dcn_base::measures::ExecutionMillis;
use dcn_base::measures::RamKilobytes;
use dcn_base::measures::TaskQueueDepth;
use dcn_base::measures::TimestampMillis;
use dcn_base::measures::UtilizationBasisPoints;

/// One sample of a node's behaviour, as `types.Metrics` carried it.
pub struct SystemMetrics {
    pub node_id: NodeId,
    pub cpu_utilization: UtilizationBasisPoints,
    pub gpu_utilization: UtilizationBasisPoints,
    pub ram_usage: RamKilobytes,
    pub network_bandwidth: BandwidthKilobitsPerSecond,
    pub task_queue_depth: TaskQueueDepth,
    pub active_task_count: ActiveTaskCount,
    pub average_task_completion: ExecutionMillis,
    pub timestamp: TimestampMillis,
}

impl SystemMetrics {
    /// A zeroed sample for a node, used before the first heartbeat arrives.
    pub fn zeroed(node_id: NodeId) -> SystemMetrics {
        SystemMetrics {
            node_id,
            cpu_utilization: UtilizationBasisPoints::ZERO,
            gpu_utilization: UtilizationBasisPoints::ZERO,
            ram_usage: RamKilobytes::ZERO,
            network_bandwidth: BandwidthKilobitsPerSecond::ZERO,
            task_queue_depth: TaskQueueDepth::default(),
            active_task_count: ActiveTaskCount::default(),
            average_task_completion: ExecutionMillis::ZERO,
            timestamp: TimestampMillis::ZERO,
        }
    }

    /// This sample's RAM usage as basis points of the node's total RAM, which
    /// is the ratio the Zig scheduler's score used.
    pub fn ram_usage_ratio(&self, total_ram: RamKilobytes) -> UtilizationBasisPoints {
        UtilizationBasisPoints::new(self.ram_usage.ratio_basis_points(total_ram))
    }
}

impl fmt::Debug for SystemMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SystemMetrics")
            .field("node_id", &self.node_id)
            .field("cpu_utilization", &self.cpu_utilization)
            .field("gpu_utilization", &self.gpu_utilization)
            .field("ram_usage", &self.ram_usage)
            .field("network_bandwidth", &self.network_bandwidth)
            .field("task_queue_depth", &self.task_queue_depth)
            .field("active_task_count", &self.active_task_count)
            .field("average_task_completion", &self.average_task_completion)
            .field("timestamp", &self.timestamp)
            .finish()
    }
}

impl Clone for SystemMetrics {
    fn clone(&self) -> Self {
        SystemMetrics {
            node_id: self.node_id.clone(),
            cpu_utilization: self.cpu_utilization,
            gpu_utilization: self.gpu_utilization,
            ram_usage: self.ram_usage,
            network_bandwidth: self.network_bandwidth,
            task_queue_depth: self.task_queue_depth,
            active_task_count: self.active_task_count,
            average_task_completion: self.average_task_completion,
            timestamp: self.timestamp,
        }
    }
}

impl PartialEq for SystemMetrics {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
            && self.cpu_utilization == other.cpu_utilization
            && self.gpu_utilization == other.gpu_utilization
            && self.ram_usage == other.ram_usage
            && self.network_bandwidth == other.network_bandwidth
            && self.task_queue_depth == other.task_queue_depth
            && self.active_task_count == other.active_task_count
            && self.average_task_completion == other.average_task_completion
            && self.timestamp == other.timestamp
    }
}

impl Eq for SystemMetrics {}

impl std::hash::Hash for SystemMetrics {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.cpu_utilization.hash(state);
        self.gpu_utilization.hash(state);
        self.ram_usage.hash(state);
        self.network_bandwidth.hash(state);
        self.task_queue_depth.hash(state);
        self.active_task_count.hash(state);
        self.average_task_completion.hash(state);
        self.timestamp.hash(state);
    }
}

impl Default for SystemMetrics {
    fn default() -> Self {
        SystemMetrics::zeroed(NodeId::default())
    }
}
