//! What a node advertises it can contribute.
//!
//! `src/utils/types.zig`'s `NodeResources`, with integer measures in place of
//! the `f64` gigabyte and percentage fields.

use std::fmt;

use dcn_base::ids::NodeId;
use dcn_base::measures::ContributionBasisPoints;
use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::PriorityLevel;
use dcn_base::measures::RamKilobytes;

/// A node's capacity and the share of it the node offers to the cluster.
pub struct NodeResources {
    pub node_id: NodeId,
    pub total_cpu_cores: CpuCoreCount,
    pub total_gpu_devices: GpuDeviceCount,
    pub total_ram: RamKilobytes,
    pub available_cpu_cores: CpuCoreCount,
    pub available_gpu_devices: GpuDeviceCount,
    pub available_ram: RamKilobytes,
    pub contribution: ContributionBasisPoints,
    pub priority: PriorityLevel,
}

impl NodeResources {
    /// The resources a freshly started worker reports: everything it owns,
    /// scaled by its contribution setting.
    pub fn advertised(
        node_id: NodeId,
        total_cpu_cores: CpuCoreCount,
        total_gpu_devices: GpuDeviceCount,
        total_ram: RamKilobytes,
        contribution: ContributionBasisPoints,
        priority: PriorityLevel,
    ) -> NodeResources {
        NodeResources {
            node_id,
            total_cpu_cores,
            total_gpu_devices,
            total_ram,
            available_cpu_cores: total_cpu_cores.scaled_by(contribution),
            available_gpu_devices: total_gpu_devices.scaled_by(contribution),
            available_ram: total_ram.scaled_by(contribution),
            contribution,
            priority,
        }
    }

    /// Shrinks the available share, used when the admin console lowers a node's
    /// contribution limit.
    pub fn with_contribution(&self, contribution: ContributionBasisPoints) -> NodeResources {
        NodeResources {
            node_id: self.node_id.clone(),
            total_cpu_cores: self.total_cpu_cores,
            total_gpu_devices: self.total_gpu_devices,
            total_ram: self.total_ram,
            available_cpu_cores: self.total_cpu_cores.scaled_by(contribution),
            available_gpu_devices: self.total_gpu_devices.scaled_by(contribution),
            available_ram: self.total_ram.scaled_by(contribution),
            contribution,
            priority: self.priority,
        }
    }

    pub fn with_priority(&self, priority: PriorityLevel) -> NodeResources {
        NodeResources {
            node_id: self.node_id.clone(),
            total_cpu_cores: self.total_cpu_cores,
            total_gpu_devices: self.total_gpu_devices,
            total_ram: self.total_ram,
            available_cpu_cores: self.available_cpu_cores,
            available_gpu_devices: self.available_gpu_devices,
            available_ram: self.available_ram,
            contribution: self.contribution,
            priority,
        }
    }

    pub fn can_satisfy(&self, requirements: &crate::requirements::TaskResourceRequirements) -> bool {
        self.available_cpu_cores >= requirements.cpu_cores
            && self.available_gpu_devices >= requirements.gpu_devices
            && self.available_ram >= requirements.ram
    }
}

impl fmt::Debug for NodeResources {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NodeResources")
            .field("node_id", &self.node_id)
            .field("total_cpu_cores", &self.total_cpu_cores)
            .field("total_gpu_devices", &self.total_gpu_devices)
            .field("total_ram", &self.total_ram)
            .field("available_cpu_cores", &self.available_cpu_cores)
            .field("available_gpu_devices", &self.available_gpu_devices)
            .field("available_ram", &self.available_ram)
            .field("contribution", &self.contribution)
            .field("priority", &self.priority)
            .finish()
    }
}

impl Clone for NodeResources {
    fn clone(&self) -> Self {
        NodeResources {
            node_id: self.node_id.clone(),
            total_cpu_cores: self.total_cpu_cores,
            total_gpu_devices: self.total_gpu_devices,
            total_ram: self.total_ram,
            available_cpu_cores: self.available_cpu_cores,
            available_gpu_devices: self.available_gpu_devices,
            available_ram: self.available_ram,
            contribution: self.contribution,
            priority: self.priority,
        }
    }
}

impl PartialEq for NodeResources {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
            && self.total_cpu_cores == other.total_cpu_cores
            && self.total_gpu_devices == other.total_gpu_devices
            && self.total_ram == other.total_ram
            && self.available_cpu_cores == other.available_cpu_cores
            && self.available_gpu_devices == other.available_gpu_devices
            && self.available_ram == other.available_ram
            && self.contribution == other.contribution
            && self.priority == other.priority
    }
}

impl Eq for NodeResources {}

impl std::hash::Hash for NodeResources {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.total_cpu_cores.hash(state);
        self.total_gpu_devices.hash(state);
        self.total_ram.hash(state);
        self.available_cpu_cores.hash(state);
        self.available_gpu_devices.hash(state);
        self.available_ram.hash(state);
        self.contribution.hash(state);
        self.priority.hash(state);
    }
}

impl Default for NodeResources {
    fn default() -> Self {
        NodeResources {
            node_id: NodeId::default(),
            total_cpu_cores: CpuCoreCount::default(),
            total_gpu_devices: GpuDeviceCount::default(),
            total_ram: RamKilobytes::default(),
            available_cpu_cores: CpuCoreCount::default(),
            available_gpu_devices: GpuDeviceCount::default(),
            available_ram: RamKilobytes::default(),
            contribution: ContributionBasisPoints::default(),
            priority: PriorityLevel::default(),
        }
    }
}
