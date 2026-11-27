//! Aggregation logic.

use std::fmt;

use dcn_base::constants::COORDINATOR_SENDER_NAME;
use dcn_base::ids::NodeId;
use dcn_base::measures::ActiveTaskCount;
use dcn_base::measures::BandwidthKilobitsPerSecond;
use dcn_base::measures::TaskQueueDepth;
use dcn_base::measures::TimestampMillis;
use dcn_base::measures::UtilizationBasisPoints;
use dcn_model::metrics::SystemMetrics;
use dcn_model::node::NodeSnapshot;
use dcn_model::task::TaskSnapshot;

/// A per-node metrics reading, exposed so the admin `node-metrics` command
/// (which the Zig coordinator did not implement) can return something honest.
pub struct NodeMetrics {
    pub node_id: NodeId,
    pub metrics: SystemMetrics,
}

impl NodeMetrics {
    pub fn new(node_id: NodeId, metrics: SystemMetrics) -> NodeMetrics {
        NodeMetrics { node_id, metrics }
    }
}

impl fmt::Debug for NodeMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NodeMetrics")
            .field("node_id", &self.node_id)
            .field("metrics", &self.metrics)
            .finish()
    }
}

impl Clone for NodeMetrics {
    fn clone(&self) -> Self {
        NodeMetrics {
            node_id: self.node_id.clone(),
            metrics: self.metrics.clone(),
        }
    }
}

impl PartialEq for NodeMetrics {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id && self.metrics == other.metrics
    }
}

impl Eq for NodeMetrics {}

impl std::hash::Hash for NodeMetrics {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.metrics.hash(state);
    }
}

impl Default for NodeMetrics {
    fn default() -> Self {
        NodeMetrics {
            node_id: NodeId::default(),
            metrics: SystemMetrics::default(),
        }
    }
}

/// Aggregates metrics over a snapshot.
pub struct MetricsAggregator;

impl MetricsAggregator {
    /// Builds the network-wide aggregate the coordinator reports, summing the
    /// real per-node bandwidth each worker measures.
    pub fn aggregate(
        nodes: &NodeSnapshot,
        tasks: &TaskSnapshot,
        now: TimestampMillis,
    ) -> SystemMetrics {
        let mut total_cpu_util_bp: u64 = 0;
        let mut total_gpu_util_bp: u64 = 0;
        let mut total_ram_usage_kb: u64 = 0;
        let mut node_count: u32 = 0;
        let mut total_bandwidth: u64 = 0;

        for node in nodes.nodes.iter() {
            if !node.is_alive() {
                continue;
            }
            total_cpu_util_bp += u64::from(node.metrics.cpu_utilization.as_u32());
            total_gpu_util_bp += u64::from(node.metrics.gpu_utilization.as_u32());
            total_ram_usage_kb = total_ram_usage_kb.saturating_add(node.metrics.ram_usage.as_u64());
            node_count = node_count.saturating_add(1);
            total_bandwidth = total_bandwidth
                .saturating_add(node.metrics.network_bandwidth.as_u64());
        }

        let cpu_avg_bp = if node_count > 0 {
            (total_cpu_util_bp / u64::from(node_count)) as u32
        } else {
            0
        };
        let gpu_avg_bp = if node_count > 0 {
            (total_gpu_util_bp / u64::from(node_count)) as u32
        } else {
            0
        };

        // Queue depth and in-flight count are counted from the task table
        // itself, which is the cluster-wide truth.
        let mut queue_depth: u32 = 0;
        let mut in_flight: u32 = 0;
        for task in tasks.iter() {
            if task.status.is_queued() {
                queue_depth = queue_depth.saturating_add(1);
            } else if task.status.is_in_flight() {
                in_flight = in_flight.saturating_add(1);
            }
        }

        let mut aggregate = SystemMetrics::zeroed(NodeId::from_text(COORDINATOR_SENDER_NAME));
        aggregate.cpu_utilization = UtilizationBasisPoints::new(cpu_avg_bp);
        aggregate.gpu_utilization = UtilizationBasisPoints::new(gpu_avg_bp);
        aggregate.ram_usage = dcn_base::measures::RamKilobytes::new(total_ram_usage_kb);
        aggregate.network_bandwidth = BandwidthKilobitsPerSecond::new(total_bandwidth);
        aggregate.task_queue_depth = TaskQueueDepth::new(queue_depth);
        aggregate.active_task_count = ActiveTaskCount::new(in_flight);
        aggregate.timestamp = now;
        aggregate
    }

    /// Per-node reading, for the admin console's `node-metrics` command.
    pub fn node_reading(node_id: &NodeId, nodes: &NodeSnapshot) -> Option<NodeMetrics> {
        nodes
            .find(node_id)
            .map(|node| NodeMetrics::new(node.node_id.clone(), node.metrics.clone()))
    }

    /// Formats the aggregate the admin `metrics` command reports. The Zig
    /// coordinator emitted `{alive_nodes:N,tasks:N}`, which is not valid JSON;
    /// this emits the valid form.
    pub fn format_admin_metrics(nodes: &NodeSnapshot, tasks: &TaskSnapshot) -> String {
        let mut text = String::from("{\"alive_nodes\":");
        text.push_str(nodes.alive_count().to_string().as_str());
        text.push_str(",\"tasks\":");
        text.push_str(tasks.len().to_string().as_str());
        text.push('}');
        text
    }

    /// Formats one node's metrics as JSON for the `node-metrics` command.
    pub fn format_node_metrics(node_id: &NodeId, metrics: &SystemMetrics) -> String {
        format!(
            "{{\"node_id\":\"{}\",\"cpu_utilization\":{},\"gpu_utilization\":{},\"ram_usage_mb\":{},\"network_bandwidth_kbps\":{},\"task_queue_depth\":{},\"active_task_count\":{},\"average_task_completion_ms\":{},\"timestamp\":{}}}",
            node_id.as_text(),
            metrics.cpu_utilization.as_percent_f64(),
            metrics.gpu_utilization.as_percent_f64(),
            metrics.ram_usage.as_megabytes_f64(),
            metrics.network_bandwidth.as_u64(),
            metrics.task_queue_depth.as_u32(),
            metrics.active_task_count.as_u32(),
            metrics.average_task_completion.as_u64(),
            metrics.timestamp.as_i64(),
        )
    }
}

impl fmt::Debug for MetricsAggregator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MetricsAggregator")
    }
}

impl Clone for MetricsAggregator {
    fn clone(&self) -> Self {
        MetricsAggregator
    }
}

impl Copy for MetricsAggregator {}

impl PartialEq for MetricsAggregator {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for MetricsAggregator {}

impl std::hash::Hash for MetricsAggregator {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for MetricsAggregator {
    fn default() -> Self {
        MetricsAggregator
    }
}

#[cfg(test)]
mod tests {
    use super::MetricsAggregator;
    use dcn_base::bytes::BytePayload;
    use dcn_base::ids::NodeId;
    use dcn_base::ids::TaskId;
    use dcn_base::measures::ContributionBasisPoints;
    use dcn_base::measures::CpuCoreCount;
    use dcn_base::measures::GpuDeviceCount;
    use dcn_base::measures::PriorityLevel;
    use dcn_base::measures::RamKilobytes;
    use dcn_base::measures::TimeoutMillis;
    use dcn_base::measures::TimestampMillis;
    use dcn_base::measures::UtilizationBasisPoints;
    use dcn_base::task_status::TaskStatus;
    use dcn_model::metrics::SystemMetrics;
    use dcn_model::node::ComputeNode;
    use dcn_model::node::NodeSnapshot;
    use dcn_model::requirements::TaskResourceRequirements;
    use dcn_model::resources::NodeResources;
    use dcn_model::task::ComputeTask;
    use dcn_model::task::TaskSnapshot;

    fn one_alive_node() -> NodeSnapshot {
        let node_id = NodeId::from_text("n1");
        let mut metrics = SystemMetrics::zeroed(node_id.clone());
        metrics.cpu_utilization = UtilizationBasisPoints::from_percent_f64(50.0);
        let resources = NodeResources::advertised(
            node_id.clone(),
            CpuCoreCount::new(4),
            GpuDeviceCount::ZERO,
            RamKilobytes::new(8 * 1024 * 1024),
            ContributionBasisPoints::FULL,
            PriorityLevel::NORMAL,
        );
        NodeSnapshot::from_nodes(vec![ComputeNode::from_heartbeat(
            node_id,
            resources,
            metrics,
            TimestampMillis::new(5),
        )])
    }

    fn task(id: &str) -> ComputeTask {
        ComputeTask::queued(
            TaskId::from_text(id),
            BytePayload::from_slice(b"x"),
            TaskResourceRequirements::new(
                CpuCoreCount::new(1),
                GpuDeviceCount::ZERO,
                RamKilobytes::new(64),
            ),
            TimeoutMillis::new(1000),
            PriorityLevel::new(5),
            TimestampMillis::new(1),
        )
    }

    #[test]
    fn queue_depth_counts_only_queued_tasks() {
        let nodes = one_alive_node();
        let mut completed = task("done");
        completed.status = TaskStatus::Completed;
        let tasks = TaskSnapshot {
            tasks: vec![task("waiting"), completed],
        };

        let aggregate = MetricsAggregator::aggregate(&nodes, &tasks, TimestampMillis::new(10));
        assert_eq!(aggregate.task_queue_depth.as_u32(), 1);
        assert_eq!(aggregate.active_task_count.as_u32(), 0);
        assert_eq!(aggregate.cpu_utilization.as_u32(), 5000);
    }

    #[test]
    fn in_flight_tasks_are_not_queued() {
        let nodes = one_alive_node();
        let mut running = task("busy");
        running.status = TaskStatus::Running;
        let tasks = TaskSnapshot {
            tasks: vec![running],
        };
        let aggregate = MetricsAggregator::aggregate(&nodes, &tasks, TimestampMillis::new(10));
        assert_eq!(aggregate.task_queue_depth.as_u32(), 0);
        assert_eq!(aggregate.active_task_count.as_u32(), 1);
    }

    #[test]
    fn admin_metrics_are_valid_json() {
        let nodes = one_alive_node();
        let tasks = TaskSnapshot {
            tasks: vec![task("a"), task("b")],
        };
        assert_eq!(
            MetricsAggregator::format_admin_metrics(&nodes, &tasks),
            "{\"alive_nodes\":1,\"tasks\":2}"
        );
    }
}
