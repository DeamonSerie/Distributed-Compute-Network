//! Real resource detection on Linux, with sane fallbacks elsewhere.

use std::fmt;

use dcn_base::measures::BandwidthKilobitsPerSecond;
use dcn_base::measures::ContributionBasisPoints;
use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::PriorityLevel;
use dcn_base::measures::RamKilobytes;
use dcn_base::measures::TimestampMillis;
use dcn_base::measures::UtilizationBasisPoints;
use dcn_model::info::OperatingSystem;
use dcn_model::info::SystemInfo;
use dcn_model::metrics::SystemMetrics;
use dcn_model::resources::NodeResources;
use dcn_runtime::fs::FsRoot;
use dcn_runtime::locking::Lock;
use dcn_transport::InterfaceSampler;

/// The raw `user..idle` counters a single `/proc/stat` read yields.
pub struct CpuUsageCounters {
    pub idle: u64,
    pub total: u64,
}

impl CpuUsageCounters {
    pub fn new(idle: u64, total: u64) -> CpuUsageCounters {
        CpuUsageCounters { idle, total }
    }
}

impl fmt::Debug for CpuUsageCounters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CpuUsageCounters")
            .field("idle", &self.idle)
            .field("total", &self.total)
            .finish()
    }
}

impl Clone for CpuUsageCounters {
    fn clone(&self) -> Self {
        CpuUsageCounters {
            idle: self.idle,
            total: self.total,
        }
    }
}

impl Copy for CpuUsageCounters {}

impl PartialEq for CpuUsageCounters {
    fn eq(&self, other: &Self) -> bool {
        self.idle == other.idle && self.total == other.total
    }
}

impl Eq for CpuUsageCounters {}

impl std::hash::Hash for CpuUsageCounters {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.idle.hash(state);
        self.total.hash(state);
    }
}

impl Default for CpuUsageCounters {
    fn default() -> Self {
        CpuUsageCounters { idle: 0, total: 0 }
    }
}

/// Keeps the previous `/proc/stat` totals so utilisation is a delta between
/// two samples rather than a meaningless instantaneous ratio.
pub struct CpuUsageSampler {
    pub previous: Option<CpuUsageCounters>,
}

impl CpuUsageSampler {
    pub fn new() -> CpuUsageSampler {
        CpuUsageSampler { previous: None }
    }

    /// Returns the busy fraction since the previous call, or `None` when this
    /// is the first sample (no baseline yet) or `/proc/stat` is unavailable.
    pub fn sample(&mut self, fs_root: &FsRoot) -> Option<UtilizationBasisPoints> {
        let current = read_cpu_counters(fs_root)?;
        self.advance(current)
    }

    /// Folds in a fresh counter reading and returns the busy fraction since the
    /// last one, or `None` when there is no baseline yet.
    pub fn advance(&mut self, current: CpuUsageCounters) -> Option<UtilizationBasisPoints> {
        let result = match self.previous {
            Some(previous) => {
                let total_delta = current.total.saturating_sub(previous.total);
                let idle_delta = current.idle.saturating_sub(previous.idle);
                if total_delta == 0 {
                    Some(UtilizationBasisPoints::ZERO)
                } else {
                    let busy_delta = total_delta.saturating_sub(idle_delta);
                    let percent = busy_delta as f64 * 100.0 / total_delta as f64;
                    Some(UtilizationBasisPoints::from_percent_f64(percent))
                }
            }
            None => None,
        };
        self.previous = Some(current);
        result
    }
}

impl fmt::Debug for CpuUsageSampler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CpuUsageSampler")
            .field("previous", &self.previous)
            .finish()
    }
}

impl Clone for CpuUsageSampler {
    fn clone(&self) -> Self {
        CpuUsageSampler {
            previous: self.previous,
        }
    }
}

impl PartialEq for CpuUsageSampler {
    fn eq(&self, other: &Self) -> bool {
        self.previous == other.previous
    }
}

impl Eq for CpuUsageSampler {}

impl std::hash::Hash for CpuUsageSampler {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.previous.hash(state);
    }
}

impl Default for CpuUsageSampler {
    fn default() -> Self {
        CpuUsageSampler::new()
    }
}

/// Detected hardware plus live utilisation.
pub struct ResourceMonitor {
    pub system_info: SystemInfo,
    pub contribution: ContributionBasisPoints,
    pub priority: PriorityLevel,
    pub fs_root: FsRoot,
    pub cpu_sampler: Lock<CpuUsageSampler>,
    pub bandwidth_sampler: Lock<InterfaceSampler>,
}

impl ResourceMonitor {
    pub fn new(
        contribution: ContributionBasisPoints,
        priority: PriorityLevel,
    ) -> ResourceMonitor {
        let now = TimestampMillis::new(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0),
        );
        let system_info = detect_system_info(now);
        ResourceMonitor {
            system_info,
            contribution,
            priority,
            fs_root: FsRoot::at("/"),
            cpu_sampler: Lock::new(CpuUsageSampler::new()),
            bandwidth_sampler: Lock::new(InterfaceSampler::new()),
        }
    }

    pub fn total_cpu_cores(&self) -> CpuCoreCount {
        self.system_info.cpu_cores
    }

    pub fn total_gpu_devices(&self) -> GpuDeviceCount {
        self.system_info.gpu_devices
    }

    pub fn total_ram(&self) -> RamKilobytes {
        self.system_info.ram
    }

    pub fn advertised_resources(&self, node_id: dcn_base::ids::NodeId) -> NodeResources {
        NodeResources::advertised(
            node_id,
            self.total_cpu_cores(),
            self.total_gpu_devices(),
            self.total_ram(),
            self.contribution,
            self.priority,
        )
    }

    /// Samples current utilisation. Real on Linux, honest zeros elsewhere.
    pub fn sample_metrics(&self, node_id: dcn_base::ids::NodeId, now: TimestampMillis) -> SystemMetrics {
        let cpu_bp = self
            .cpu_sampler
            .lock()
            .sample(&self.fs_root)
            .unwrap_or(UtilizationBasisPoints::ZERO);
        let ram_kb = if self.system_info.operating_system.is_linux() {
            sample_ram_linux(&self.fs_root)
        } else {
            RamKilobytes::ZERO
        };
        let mut metrics = SystemMetrics::zeroed(node_id);
        metrics.cpu_utilization = cpu_bp;
        metrics.gpu_utilization = UtilizationBasisPoints::ZERO;
        metrics.ram_usage = ram_kb;
        metrics.timestamp = now;
        metrics.network_bandwidth = self.sample_bandwidth();
        metrics
    }

    /// Sums the per-interface throughput deltas the pnet sampler reports,
    /// skipping loopback.
    pub fn sample_bandwidth(&self) -> BandwidthKilobitsPerSecond {
        let mut total: u64 = 0;
        for (name, rate) in self.bandwidth_sampler.lock().sample().iter() {
            if name == "lo" {
                continue;
            }
            total = total.saturating_add(rate.as_u64());
        }
        BandwidthKilobitsPerSecond::new(total)
    }
}

fn detect_system_info(now: TimestampMillis) -> SystemInfo {
    let operating_system = OperatingSystem::detect();
    let (cpu_cores, ram_kb, gpu_devices) = if operating_system.is_linux() {
        (detect_cpu_cores_linux(), detect_ram_linux(), detect_gpu_linux())
    } else {
        (4u32, RamKilobytes::new(16 * 1024 * 1024), 0u32)
    };
    SystemInfo::new(
        operating_system,
        CpuCoreCount::new(cpu_cores),
        GpuDeviceCount::new(gpu_devices),
        ram_kb,
        now,
    )
}

fn detect_cpu_cores_linux() -> u32 {
    let content = FsRoot::at("/").read_pseudo_file("/proc/cpuinfo");
    match content {
        Some(text) => text.lines().filter(|line| line.starts_with("processor")).count() as u32,
        None => 4,
    }
    .max(1)
}

fn detect_ram_linux() -> RamKilobytes {
    let content = FsRoot::at("/").read_pseudo_file("/proc/meminfo");
    match content {
        Some(text) => {
            for line in text.lines() {
                if line.starts_with("MemTotal:") {
                    let value: u64 = line
                        .split_whitespace()
                        .nth(1)
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(16 * 1024 * 1024);
                    return RamKilobytes::new(value);
                }
            }
            RamKilobytes::new(16 * 1024 * 1024)
        }
        None => RamKilobytes::new(16 * 1024 * 1024),
    }
}

fn detect_gpu_linux() -> u32 {
    // Count DRM card devices, not the connector entries (`card0-DP-1`) that
    // share the directory.
    let listing = FsRoot::at("/").list_directory("/sys/class/drm");
    match listing {
        Ok(listing) => listing
            .entries
            .iter()
            .filter(|entry| is_drm_card(entry.name.as_text().as_ref()))
            .count() as u32,
        Err(_) => 0,
    }
}

fn is_drm_card(name: &str) -> bool {
    match name.strip_prefix("card") {
        Some(rest) => !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()),
        None => false,
    }
}

fn read_cpu_counters(fs_root: &FsRoot) -> Option<CpuUsageCounters> {
    let content = fs_root.read_pseudo_file("/proc/stat")?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("cpu ") {
            let values: Vec<u64> = rest
                .split_whitespace()
                .filter_map(|value| value.parse().ok())
                .collect();
            if values.len() < 4 {
                return None;
            }
            let total: u64 = values.iter().fold(0u64, |acc, value| acc.saturating_add(*value));
            let idle = values[3].saturating_add(*values.get(4).unwrap_or(&0));
            return Some(CpuUsageCounters::new(idle, total));
        }
    }
    None
}

fn sample_ram_linux(fs_root: &FsRoot) -> RamKilobytes {
    let content = fs_root.read_pseudo_file("/proc/meminfo");
    match content {
        Some(text) => {
            let mut total_kb: u64 = 0;
            let mut available_kb: u64 = 0;
            for line in text.lines() {
                if line.starts_with("MemTotal:") {
                    total_kb = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(total_kb);
                }
                if line.starts_with("MemAvailable:") {
                    available_kb = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(available_kb);
                }
            }
            if total_kb > 0 && available_kb > 0 {
                return RamKilobytes::new(total_kb.saturating_sub(available_kb));
            }
            RamKilobytes::ZERO
        }
        None => RamKilobytes::ZERO,
    }
}

impl fmt::Debug for ResourceMonitor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResourceMonitor")
            .field("system_info", &self.system_info)
            .finish()
    }
}

impl Clone for ResourceMonitor {
    fn clone(&self) -> Self {
        ResourceMonitor {
            system_info: self.system_info,
            contribution: self.contribution,
            priority: self.priority,
            fs_root: self.fs_root.clone(),
            cpu_sampler: self.cpu_sampler.clone(),
            bandwidth_sampler: self.bandwidth_sampler.clone(),
        }
    }
}

impl PartialEq for ResourceMonitor {
    fn eq(&self, other: &Self) -> bool {
        self.system_info == other.system_info
            && self.contribution == other.contribution
            && self.priority == other.priority
    }
}

impl Eq for ResourceMonitor {}

impl std::hash::Hash for ResourceMonitor {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.system_info.hash(state);
        self.contribution.hash(state);
        self.priority.hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::CpuUsageCounters;
    use super::CpuUsageSampler;
    use super::is_drm_card;

    #[test]
    fn first_cpu_sample_has_no_baseline() {
        let mut sampler = CpuUsageSampler::new();
        assert_eq!(
            sampler.advance(CpuUsageCounters::new(100, 200)),
            None
        );
    }

    #[test]
    fn cpu_delta_is_measured_between_samples() {
        let mut sampler = CpuUsageSampler::new();
        sampler.advance(CpuUsageCounters::new(100, 200));
        // 50 idle of 100 total elapsed => 50% busy.
        let usage = sampler.advance(CpuUsageCounters::new(150, 300)).unwrap();
        assert_eq!(usage.as_percent_f64(), 50.0);
    }

    #[test]
    fn counter_regression_still_reports_a_number() {
        let mut sampler = CpuUsageSampler::new();
        sampler.advance(CpuUsageCounters::new(100, 200));
        // Counters that appear to go backwards saturate rather than panic.
        let usage = sampler.advance(CpuUsageCounters::new(0, 0)).unwrap();
        assert!(usage.as_u32() <= 10_000);
    }

    #[test]
    fn only_numeric_card_entries_count_as_gpus() {
        assert!(is_drm_card("card0"));
        assert!(is_drm_card("card12"));
        assert!(!is_drm_card("card0-DP-1"));
        assert!(!is_drm_card("renderD128"));
        assert!(!is_drm_card("version"));
    }
}
