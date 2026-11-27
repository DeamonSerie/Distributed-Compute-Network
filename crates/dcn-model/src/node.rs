//! A node in the cluster, as the coordinator tracks it.

use std::fmt;

use dcn_base::bytes::ByteString;
use dcn_base::ids::NodeId;
use dcn_base::measures::PortNumber;
use dcn_base::measures::TimestampMillis;

use crate::metrics::SystemMetrics;
use crate::resources::NodeResources;

/// Where a node can be reached. Zig stored the literal string `"unknown"` here.
pub struct NodeAddress {
    pub text: ByteString,
}

impl NodeAddress {
    pub fn new(text: &str) -> NodeAddress {
        NodeAddress {
            text: ByteString::from_text(text),
        }
    }

    pub fn unknown() -> NodeAddress {
        NodeAddress {
            text: ByteString::from_text("unknown"),
        }
    }

    pub fn as_text(&self) -> String {
        self.text.as_text().into_owned()
    }

    pub fn is_known(&self) -> bool {
        self.text.as_text().as_ref() != "unknown"
    }
}

impl fmt::Debug for NodeAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeAddress({:?})", self.as_text())
    }
}

impl fmt::Display for NodeAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

impl Clone for NodeAddress {
    fn clone(&self) -> Self {
        NodeAddress {
            text: self.text.clone(),
        }
    }
}

impl PartialEq for NodeAddress {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for NodeAddress {}

impl std::hash::Hash for NodeAddress {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

impl Default for NodeAddress {
    fn default() -> Self {
        NodeAddress::unknown()
    }
}

/// Whether the coordinator still trusts a node.
pub enum NodeLiveness {
    Alive,
    MarkedDead,
}

impl NodeLiveness {
    pub fn is_alive(self) -> bool {
        matches!(self, NodeLiveness::Alive)
    }

    /// The `u1` the Zig JSON writer printed: 1 for a live node.
    pub fn as_wire_integer(self) -> u8 {
        match self {
            NodeLiveness::Alive => 1,
            NodeLiveness::MarkedDead => 0,
        }
    }

    pub fn as_label(self) -> &'static str {
        match self {
            NodeLiveness::Alive => "alive",
            NodeLiveness::MarkedDead => "dead",
        }
    }
}

impl fmt::Debug for NodeLiveness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeLiveness::{}", self.as_label())
    }
}

impl Clone for NodeLiveness {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for NodeLiveness {}

impl PartialEq for NodeLiveness {
    fn eq(&self, other: &Self) -> bool {
        self.as_wire_integer() == other.as_wire_integer()
    }
}

impl Eq for NodeLiveness {}

impl std::hash::Hash for NodeLiveness {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_wire_integer().hash(state);
    }
}

impl Default for NodeLiveness {
    fn default() -> Self {
        NodeLiveness::MarkedDead
    }
}

/// A worker the coordinator knows about.
///
/// The Zig `Node` also held the node's `std.net.Stream`. Sockets are not part
/// of the model here: `dcn-transport` keeps the connection registry, keyed by
/// node id, so the model stays `Send`, `Sync` and comparable.
pub struct ComputeNode {
    pub node_id: NodeId,
    pub address: NodeAddress,
    pub port: PortNumber,
    pub last_heartbeat: TimestampMillis,
    pub resources: NodeResources,
    pub metrics: SystemMetrics,
    pub liveness: NodeLiveness,
}

impl ComputeNode {
    /// The node a heartbeat describes: alive, heartbeat timestamped `now`.
    pub fn from_heartbeat(
        node_id: NodeId,
        resources: NodeResources,
        metrics: SystemMetrics,
        now: TimestampMillis,
    ) -> ComputeNode {
        ComputeNode {
            node_id,
            address: NodeAddress::unknown(),
            port: PortNumber::default(),
            last_heartbeat: now,
            resources,
            metrics,
            liveness: NodeLiveness::Alive,
        }
    }

    pub fn with_liveness(&self, liveness: NodeLiveness) -> ComputeNode {
        ComputeNode {
            node_id: self.node_id.clone(),
            address: self.address.clone(),
            port: self.port,
            last_heartbeat: self.last_heartbeat,
            resources: self.resources.clone(),
            metrics: self.metrics.clone(),
            liveness,
        }
    }

    pub fn with_heartbeat(&self, resources: NodeResources, metrics: SystemMetrics, now: TimestampMillis) -> ComputeNode {
        ComputeNode {
            node_id: self.node_id.clone(),
            address: self.address.clone(),
            port: self.port,
            last_heartbeat: now,
            resources,
            metrics,
            liveness: NodeLiveness::Alive,
        }
    }

    pub fn with_resources(&self, resources: NodeResources) -> ComputeNode {
        ComputeNode {
            node_id: self.node_id.clone(),
            address: self.address.clone(),
            port: self.port,
            last_heartbeat: self.last_heartbeat,
            resources,
            metrics: self.metrics.clone(),
            liveness: self.liveness,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.liveness.is_alive()
    }
}

impl fmt::Debug for ComputeNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComputeNode")
            .field("node_id", &self.node_id)
            .field("address", &self.address)
            .field("port", &self.port)
            .field("last_heartbeat", &self.last_heartbeat)
            .field("resources", &self.resources)
            .field("metrics", &self.metrics)
            .field("liveness", &self.liveness)
            .finish()
    }
}

impl Clone for ComputeNode {
    fn clone(&self) -> Self {
        ComputeNode {
            node_id: self.node_id.clone(),
            address: self.address.clone(),
            port: self.port,
            last_heartbeat: self.last_heartbeat,
            resources: self.resources.clone(),
            metrics: self.metrics.clone(),
            liveness: self.liveness,
        }
    }
}

impl PartialEq for ComputeNode {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
            && self.address == other.address
            && self.port == other.port
            && self.last_heartbeat == other.last_heartbeat
            && self.resources == other.resources
            && self.metrics == other.metrics
            && self.liveness == other.liveness
    }
}

impl Eq for ComputeNode {}

impl std::hash::Hash for ComputeNode {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.address.hash(state);
        self.port.hash(state);
        self.last_heartbeat.hash(state);
        self.resources.hash(state);
        self.metrics.hash(state);
        self.liveness.hash(state);
    }
}

impl Default for ComputeNode {
    fn default() -> Self {
        ComputeNode {
            node_id: NodeId::default(),
            address: NodeAddress::default(),
            port: PortNumber::default(),
            last_heartbeat: TimestampMillis::default(),
            resources: NodeResources::default(),
            metrics: SystemMetrics::default(),
            liveness: NodeLiveness::default(),
        }
    }
}

/// A consistent, sorted view of the node table.
///
/// The Zig state store handed out a live iterator over its hash map while other
/// threads mutated it. Snapshots are taken under one lock and sorted by node
/// id, so scheduling decisions and admin output are reproducible.
pub struct NodeSnapshot {
    pub nodes: Vec<ComputeNode>,
}

impl NodeSnapshot {
    pub fn empty() -> NodeSnapshot {
        NodeSnapshot { nodes: Vec::new() }
    }

    pub fn from_nodes(mut nodes: Vec<ComputeNode>) -> NodeSnapshot {
        nodes.sort_by(|left, right| left.node_id.cmp(&right.node_id));
        NodeSnapshot { nodes }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, ComputeNode> {
        self.nodes.iter()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn alive(&self) -> Vec<ComputeNode> {
        self.nodes
            .iter()
            .filter(|node| node.is_alive())
            .cloned()
            .collect()
    }

    pub fn alive_count(&self) -> usize {
        self.nodes.iter().filter(|node| node.is_alive()).count()
    }

    pub fn find(&self, node_id: &NodeId) -> Option<&ComputeNode> {
        self.nodes.iter().find(|node| &node.node_id == node_id)
    }

    pub fn ids(&self) -> Vec<NodeId> {
        self.nodes.iter().map(|node| node.node_id.clone()).collect()
    }

    pub fn total_cpu_cores(&self) -> dcn_base::measures::CpuCoreCount {
        let mut total: u32 = 0;
        for node in self.nodes.iter() {
            total = total.saturating_add(node.resources.total_cpu_cores.as_u32());
        }
        dcn_base::measures::CpuCoreCount::new(total)
    }

    pub fn total_gpu_devices(&self) -> dcn_base::measures::GpuDeviceCount {
        let mut total: u32 = 0;
        for node in self.nodes.iter() {
            total = total.saturating_add(node.resources.total_gpu_devices.as_u32());
        }
        dcn_base::measures::GpuDeviceCount::new(total)
    }

    pub fn total_ram(&self) -> dcn_base::measures::RamKilobytes {
        let mut total: u64 = 0;
        for node in self.nodes.iter() {
            total = total.saturating_add(node.resources.total_ram.as_u64());
        }
        dcn_base::measures::RamKilobytes::new(total)
    }
}

impl fmt::Debug for NodeSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.nodes.iter()).finish()
    }
}

impl Clone for NodeSnapshot {
    fn clone(&self) -> Self {
        NodeSnapshot {
            nodes: self.nodes.clone(),
        }
    }
}

impl PartialEq for NodeSnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.nodes == other.nodes
    }
}

impl Eq for NodeSnapshot {}

impl std::hash::Hash for NodeSnapshot {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.nodes.hash(state);
    }
}

impl Default for NodeSnapshot {
    fn default() -> Self {
        NodeSnapshot::empty()
    }
}
