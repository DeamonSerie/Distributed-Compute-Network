//! The cluster's aggregate capacity.

use std::fmt;

use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::RamKilobytes;
use crate::requirements::TaskResourceRequirements;

/// The cluster's total advertised capacity, as the scheduler sizes it.
pub struct NetworkCapacity {
    pub total_cpu_cores: CpuCoreCount,
    pub total_gpu_devices: GpuDeviceCount,
    pub total_ram: RamKilobytes,
}

impl NetworkCapacity {
    pub fn new(
        total_cpu_cores: CpuCoreCount,
        total_gpu_devices: GpuDeviceCount,
        total_ram: RamKilobytes,
    ) -> NetworkCapacity {
        NetworkCapacity {
            total_cpu_cores,
            total_gpu_devices,
            total_ram,
        }
    }

    pub fn empty() -> NetworkCapacity {
        NetworkCapacity {
            total_cpu_cores: CpuCoreCount::ZERO,
            total_gpu_devices: GpuDeviceCount::ZERO,
            total_ram: RamKilobytes::ZERO,
        }
    }

    /// True when the whole cluster still cannot host the task, which is what
    /// makes the coordinator call it unschedulable.
    pub fn can_host(&self, requirements: &TaskResourceRequirements) -> bool {
        self.total_cpu_cores >= requirements.cpu_cores
            && self.total_gpu_devices >= requirements.gpu_devices
            && self.total_ram >= requirements.ram
    }

    pub fn is_empty(&self) -> bool {
        self.total_cpu_cores == CpuCoreCount::ZERO
            && self.total_gpu_devices == GpuDeviceCount::ZERO
            && self.total_ram == RamKilobytes::ZERO
    }
}

impl fmt::Debug for NetworkCapacity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkCapacity")
            .field("total_cpu_cores", &self.total_cpu_cores)
            .field("total_gpu_devices", &self.total_gpu_devices)
            .field("total_ram", &self.total_ram)
            .finish()
    }
}

impl Clone for NetworkCapacity {
    fn clone(&self) -> Self {
        NetworkCapacity {
            total_cpu_cores: self.total_cpu_cores,
            total_gpu_devices: self.total_gpu_devices,
            total_ram: self.total_ram,
        }
    }
}

impl Copy for NetworkCapacity {}

impl PartialEq for NetworkCapacity {
    fn eq(&self, other: &Self) -> bool {
        self.total_cpu_cores == other.total_cpu_cores
            && self.total_gpu_devices == other.total_gpu_devices
            && self.total_ram == other.total_ram
    }
}

impl Eq for NetworkCapacity {}

impl std::hash::Hash for NetworkCapacity {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.total_cpu_cores.hash(state);
        self.total_gpu_devices.hash(state);
        self.total_ram.hash(state);
    }
}

impl Default for NetworkCapacity {
    fn default() -> Self {
        NetworkCapacity::empty()
    }
}
