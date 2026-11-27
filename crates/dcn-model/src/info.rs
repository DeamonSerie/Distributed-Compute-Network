//! What the local machine reports about itself.

use std::fmt;

use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::RamKilobytes;
use dcn_base::measures::TimestampMillis;

/// The operating system family the detector recognised.
pub enum OperatingSystem {
    Linux,
    MacOs,
    Windows,
    Other,
}

impl OperatingSystem {
    pub fn as_label(self) -> &'static str {
        match self {
            OperatingSystem::Linux => "linux",
            OperatingSystem::MacOs => "macos",
            OperatingSystem::Windows => "windows",
            OperatingSystem::Other => "other",
        }
    }

    pub fn is_linux(self) -> bool {
        matches!(self, OperatingSystem::Linux)
    }

    /// Detects the host family. Only Linux has a working resource monitor.
    pub fn detect() -> OperatingSystem {
        if cfg!(target_os = "linux") {
            OperatingSystem::Linux
        } else if cfg!(target_os = "macos") {
            OperatingSystem::MacOs
        } else if cfg!(target_os = "windows") {
            OperatingSystem::Windows
        } else {
            OperatingSystem::Other
        }
    }
}

impl fmt::Debug for OperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OperatingSystem::{}", self.as_label())
    }
}

impl fmt::Display for OperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_label())
    }
}

impl Clone for OperatingSystem {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for OperatingSystem {}

impl PartialEq for OperatingSystem {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for OperatingSystem {}

impl std::hash::Hash for OperatingSystem {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for OperatingSystem {
    fn default() -> Self {
        OperatingSystem::Other
    }
}

/// The hardware the node owns, as the resource monitor detected it.
pub struct SystemInfo {
    pub operating_system: OperatingSystem,
    pub cpu_cores: CpuCoreCount,
    pub gpu_devices: GpuDeviceCount,
    pub ram: RamKilobytes,
    pub detected_at: TimestampMillis,
}

impl SystemInfo {
    pub fn new(
        operating_system: OperatingSystem,
        cpu_cores: CpuCoreCount,
        gpu_devices: GpuDeviceCount,
        ram: RamKilobytes,
        detected_at: TimestampMillis,
    ) -> SystemInfo {
        SystemInfo {
            operating_system,
            cpu_cores,
            gpu_devices,
            ram,
            detected_at,
        }
    }
}

impl fmt::Debug for SystemInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SystemInfo")
            .field("operating_system", &self.operating_system)
            .field("cpu_cores", &self.cpu_cores)
            .field("gpu_devices", &self.gpu_devices)
            .field("ram", &self.ram)
            .field("detected_at", &self.detected_at)
            .finish()
    }
}

impl Clone for SystemInfo {
    fn clone(&self) -> Self {
        SystemInfo {
            operating_system: self.operating_system,
            cpu_cores: self.cpu_cores,
            gpu_devices: self.gpu_devices,
            ram: self.ram,
            detected_at: self.detected_at,
        }
    }
}

impl Copy for SystemInfo {}

impl PartialEq for SystemInfo {
    fn eq(&self, other: &Self) -> bool {
        self.operating_system == other.operating_system
            && self.cpu_cores == other.cpu_cores
            && self.gpu_devices == other.gpu_devices
            && self.ram == other.ram
            && self.detected_at == other.detected_at
    }
}

impl Eq for SystemInfo {}

impl std::hash::Hash for SystemInfo {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.operating_system.hash(state);
        self.cpu_cores.hash(state);
        self.gpu_devices.hash(state);
        self.ram.hash(state);
        self.detected_at.hash(state);
    }
}

impl Default for SystemInfo {
    fn default() -> Self {
        SystemInfo {
            operating_system: OperatingSystem::default(),
            cpu_cores: CpuCoreCount::default(),
            gpu_devices: GpuDeviceCount::default(),
            ram: RamKilobytes::default(),
            detected_at: TimestampMillis::default(),
        }
    }
}
