//! What a node has to do and what it is allowed to run.

use std::fmt;

use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::RamKilobytes;

/// The resource floor a task needs before it can be placed anywhere.
pub struct TaskResourceRequirements {
    pub cpu_cores: CpuCoreCount,
    pub gpu_devices: GpuDeviceCount,
    pub ram: RamKilobytes,
}

impl TaskResourceRequirements {
    pub fn new(
        cpu_cores: CpuCoreCount,
        gpu_devices: GpuDeviceCount,
        ram: RamKilobytes,
    ) -> TaskResourceRequirements {
        TaskResourceRequirements {
            cpu_cores,
            gpu_devices,
            ram,
        }
    }

    pub fn none() -> TaskResourceRequirements {
        TaskResourceRequirements {
            cpu_cores: CpuCoreCount::ZERO,
            gpu_devices: GpuDeviceCount::ZERO,
            ram: RamKilobytes::ZERO,
        }
    }

    pub fn requires_gpu(&self) -> bool {
        self.gpu_devices > GpuDeviceCount::ZERO
    }
}

impl fmt::Debug for TaskResourceRequirements {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskResourceRequirements")
            .field("cpu_cores", &self.cpu_cores)
            .field("gpu_devices", &self.gpu_devices)
            .field("ram", &self.ram)
            .finish()
    }
}

impl Clone for TaskResourceRequirements {
    fn clone(&self) -> Self {
        TaskResourceRequirements {
            cpu_cores: self.cpu_cores,
            gpu_devices: self.gpu_devices,
            ram: self.ram,
        }
    }
}

impl Copy for TaskResourceRequirements {}

impl PartialEq for TaskResourceRequirements {
    fn eq(&self, other: &Self) -> bool {
        self.cpu_cores == other.cpu_cores
            && self.gpu_devices == other.gpu_devices
            && self.ram == other.ram
    }
}

impl Eq for TaskResourceRequirements {}

impl std::hash::Hash for TaskResourceRequirements {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.cpu_cores.hash(state);
        self.gpu_devices.hash(state);
        self.ram.hash(state);
    }
}

impl Default for TaskResourceRequirements {
    fn default() -> Self {
        TaskResourceRequirements::none()
    }
}
