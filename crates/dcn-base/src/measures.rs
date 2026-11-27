//! Integer-valued measures.
//!
//! The Zig implementation stored resources, utilisation and timings as bare
//! `u32`/`u64`/`f64` fields, which let values of different meanings be compared
//! and swapped freely. Every measure is its own type here, floats are gone from
//! the domain model, and the `f64` forms only exist at the wire/JSON boundary
//! where they reproduce the Zig arithmetic exactly.

use std::cmp::Ordering;
use std::fmt;

/// Fixed-point denominator shared by the basis-point measures (0.01 %).
pub const BASIS_POINTS_SCALE: u32 = 10_000;

/// Number of CPU cores, total or currently available on one node.
pub struct CpuCoreCount {
    pub value: u32,
}

impl CpuCoreCount {
    pub const ZERO: CpuCoreCount = CpuCoreCount { value: 0 };

    pub fn new(value: u32) -> CpuCoreCount {
        CpuCoreCount { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn as_u64(self) -> u64 {
        u64::from(self.value)
    }

    /// Scales by a contribution fraction, truncating like the Zig `intFromFloat`
    /// conversion did.
    pub fn scaled_by(self, contribution: ContributionBasisPoints) -> CpuCoreCount {
        let scaled = self.as_u64() * u64::from(contribution.value) / 10_000;
        CpuCoreCount {
            value: scaled as u32,
        }
    }
}

impl fmt::Debug for CpuCoreCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CpuCoreCount({})", self.value)
    }
}

impl fmt::Display for CpuCoreCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for CpuCoreCount {
    fn clone(&self) -> Self {
        CpuCoreCount { value: self.value }
    }
}

impl Copy for CpuCoreCount {}

impl PartialEq for CpuCoreCount {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for CpuCoreCount {}

impl PartialOrd for CpuCoreCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CpuCoreCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for CpuCoreCount {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for CpuCoreCount {
    fn default() -> Self {
        CpuCoreCount { value: 0 }
    }
}

/// Number of GPU devices, total or currently available on one node.
pub struct GpuDeviceCount {
    pub value: u32,
}

impl GpuDeviceCount {
    pub const ZERO: GpuDeviceCount = GpuDeviceCount { value: 0 };

    pub fn new(value: u32) -> GpuDeviceCount {
        GpuDeviceCount { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn as_u64(self) -> u64 {
        u64::from(self.value)
    }

    pub fn scaled_by(self, contribution: ContributionBasisPoints) -> GpuDeviceCount {
        let scaled = self.as_u64() * u64::from(contribution.value) / 10_000;
        GpuDeviceCount {
            value: scaled as u32,
        }
    }
}

impl fmt::Debug for GpuDeviceCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GpuDeviceCount({})", self.value)
    }
}

impl fmt::Display for GpuDeviceCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for GpuDeviceCount {
    fn clone(&self) -> Self {
        GpuDeviceCount { value: self.value }
    }
}

impl Copy for GpuDeviceCount {}

impl PartialEq for GpuDeviceCount {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for GpuDeviceCount {}

impl PartialOrd for GpuDeviceCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for GpuDeviceCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for GpuDeviceCount {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for GpuDeviceCount {
    fn default() -> Self {
        GpuDeviceCount { value: 0 }
    }
}

/// An amount of RAM, in kibibytes (the unit `/proc/meminfo` reports).
pub struct RamKilobytes {
    pub value: u64,
}

impl RamKilobytes {
    pub const ZERO: RamKilobytes = RamKilobytes { value: 0 };

    pub fn new(value: u64) -> RamKilobytes {
        RamKilobytes { value }
    }

    pub fn as_u64(self) -> u64 {
        self.value
    }

    /// Gigabytes as `f64`, computed exactly like the Zig heartbeat encoder:
    /// `kb as f64 / (1024.0 * 1024.0)`.
    pub fn as_gigabytes_f64(self) -> f64 {
        self.value as f64 / (1024.0 * 1024.0)
    }

    /// Megabytes as `f64`, computed exactly like the Zig metrics encoder:
    /// `kb as f64 / 1024.0`.
    pub fn as_megabytes_f64(self) -> f64 {
        self.value as f64 / 1024.0
    }

    pub fn from_megabytes_f64(megabytes: f64) -> RamKilobytes {
        RamKilobytes {
            value: (megabytes * 1024.0) as u64,
        }
    }

    /// Reads a `f64` gigabyte field off the wire back into kibibytes.
    pub fn from_gigabytes_f64(gigabytes: f64) -> RamKilobytes {
        RamKilobytes {
            value: (gigabytes * 1024.0 * 1024.0) as u64,
        }
    }

    pub fn scaled_by(self, contribution: ContributionBasisPoints) -> RamKilobytes {
        RamKilobytes {
            value: self.value * u64::from(contribution.value) / 10_000,
        }
    }

    pub fn saturating_sub(self, other: RamKilobytes) -> RamKilobytes {
        RamKilobytes {
            value: self.value.saturating_sub(other.value),
        }
    }

    /// Usage as a fraction of capacity, in basis points (0..=10_000). A zero
    /// capacity yields zero rather than a division by zero.
    pub fn ratio_basis_points(self, capacity: RamKilobytes) -> u32 {
        if capacity.value == 0 {
            return 0;
        }
        let scaled = self.value as u128 * u128::from(BASIS_POINTS_SCALE) / capacity.value as u128;
        if scaled > u128::from(BASIS_POINTS_SCALE) {
            BASIS_POINTS_SCALE
        } else {
            scaled as u32
        }
    }
}

impl fmt::Debug for RamKilobytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RamKilobytes({} kb)", self.value)
    }
}

impl fmt::Display for RamKilobytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for RamKilobytes {
    fn clone(&self) -> Self {
        RamKilobytes { value: self.value }
    }
}

impl Copy for RamKilobytes {}

impl PartialEq for RamKilobytes {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for RamKilobytes {}

impl PartialOrd for RamKilobytes {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RamKilobytes {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for RamKilobytes {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for RamKilobytes {
    fn default() -> Self {
        RamKilobytes { value: 0 }
    }
}

/// How long a task may run before the coordinator calls it timed out.
pub struct TimeoutMillis {
    pub value: u64,
}

impl TimeoutMillis {
    pub const ZERO: TimeoutMillis = TimeoutMillis { value: 0 };

    pub fn new(value: u64) -> TimeoutMillis {
        TimeoutMillis { value }
    }

    pub fn as_u64(self) -> u64 {
        self.value
    }

    /// True when an elapsed interval has run past this timeout.
    pub fn exceeded_by(self, elapsed: ElapsedMillis) -> bool {
        elapsed.value > self.value as i64
    }
}

impl fmt::Debug for TimeoutMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TimeoutMillis({})", self.value)
    }
}

impl fmt::Display for TimeoutMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for TimeoutMillis {
    fn clone(&self) -> Self {
        TimeoutMillis { value: self.value }
    }
}

impl Copy for TimeoutMillis {}

impl PartialEq for TimeoutMillis {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for TimeoutMillis {}

impl PartialOrd for TimeoutMillis {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TimeoutMillis {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for TimeoutMillis {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for TimeoutMillis {
    fn default() -> Self {
        TimeoutMillis { value: 0 }
    }
}

/// A repeating sleep interval for heartbeat, metrics and maintenance loops.
pub struct IntervalMillis {
    pub value: u64,
}

impl IntervalMillis {
    pub fn new(value: u64) -> IntervalMillis {
        IntervalMillis { value }
    }

    pub fn as_u64(self) -> u64 {
        self.value
    }

    pub fn as_duration(self) -> std::time::Duration {
        std::time::Duration::from_millis(self.value)
    }
}

impl fmt::Debug for IntervalMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "IntervalMillis({})", self.value)
    }
}

impl fmt::Display for IntervalMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for IntervalMillis {
    fn clone(&self) -> Self {
        IntervalMillis { value: self.value }
    }
}

impl Copy for IntervalMillis {}

impl PartialEq for IntervalMillis {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for IntervalMillis {}

impl PartialOrd for IntervalMillis {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for IntervalMillis {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for IntervalMillis {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for IntervalMillis {
    fn default() -> Self {
        IntervalMillis { value: 0 }
    }
}

/// Task priority. Lower numbers are higher priority, as in the Zig scheduler.
pub struct PriorityLevel {
    pub value: u8,
}

impl PriorityLevel {
    pub const HIGHEST: PriorityLevel = PriorityLevel { value: 1 };
    pub const NORMAL: PriorityLevel = PriorityLevel { value: 5 };
    pub const EVICTABLE_FROM: u8 = 5;

    pub fn new(value: u8) -> PriorityLevel {
        PriorityLevel { value }
    }

    pub fn as_u8(self) -> u8 {
        self.value
    }

    /// True when this task outranks `other`.
    pub fn outranks(self, other: PriorityLevel) -> bool {
        self.value < other.value
    }
}

impl fmt::Debug for PriorityLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PriorityLevel({})", self.value)
    }
}

impl fmt::Display for PriorityLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for PriorityLevel {
    fn clone(&self) -> Self {
        PriorityLevel { value: self.value }
    }
}

impl Copy for PriorityLevel {}

impl PartialEq for PriorityLevel {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for PriorityLevel {}

impl PartialOrd for PriorityLevel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PriorityLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for PriorityLevel {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for PriorityLevel {
    fn default() -> Self {
        PriorityLevel { value: 5 }
    }
}

/// CPU or GPU utilisation, as basis points of a whole (10_000 == 100.00 %).
pub struct UtilizationBasisPoints {
    pub value: u32,
}

impl UtilizationBasisPoints {
    pub const ZERO: UtilizationBasisPoints = UtilizationBasisPoints { value: 0 };
    pub const FULL: UtilizationBasisPoints = UtilizationBasisPoints { value: 10_000 };

    pub fn new(value: u32) -> UtilizationBasisPoints {
        UtilizationBasisPoints { value }
    }

    /// From a percentage such as `45.5`, rounding like the Zig `intFromFloat`
    /// conversions did when they converted a percentage to a count.
    pub fn from_percent_f64(percent: f64) -> UtilizationBasisPoints {
        let scaled = (percent * 100.0).round();
        UtilizationBasisPoints {
            value: if scaled < 0.0 {
                0
            } else if scaled > 10_000.0 {
                10_000
            } else {
                scaled as u32
            },
        }
    }

    pub fn as_percent_f64(self) -> f64 {
        self.value as f64 / 100.0
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn is_over(self, threshold: UtilizationBasisPoints) -> bool {
        self.value > threshold.value
    }

    pub fn is_under(self, threshold: UtilizationBasisPoints) -> bool {
        self.value < threshold.value
    }
}

impl fmt::Debug for UtilizationBasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UtilizationBasisPoints({})", self.value)
    }
}

impl fmt::Display for UtilizationBasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for UtilizationBasisPoints {
    fn clone(&self) -> Self {
        UtilizationBasisPoints { value: self.value }
    }
}

impl Copy for UtilizationBasisPoints {}

impl PartialEq for UtilizationBasisPoints {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for UtilizationBasisPoints {}

impl PartialOrd for UtilizationBasisPoints {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for UtilizationBasisPoints {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for UtilizationBasisPoints {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for UtilizationBasisPoints {
    fn default() -> Self {
        UtilizationBasisPoints { value: 0 }
    }
}

/// The share of its own resources a node is willing to contribute, as basis
/// points of a whole (10_000 == 100 %).
pub struct ContributionBasisPoints {
    pub value: u16,
}

impl ContributionBasisPoints {
    pub const NONE: ContributionBasisPoints = ContributionBasisPoints { value: 0 };
    pub const FULL: ContributionBasisPoints = ContributionBasisPoints { value: 10_000 };
    pub const EIGHTY_PERCENT: ContributionBasisPoints = ContributionBasisPoints { value: 8_000 };

    pub fn new(value: u16) -> ContributionBasisPoints {
        ContributionBasisPoints {
            value: if value > 10_000 { 10_000 } else { value },
        }
    }

    pub fn from_fraction_f64(fraction: f64) -> ContributionBasisPoints {
        let scaled = (fraction * 10_000.0).round();
        ContributionBasisPoints {
            value: if scaled < 0.0 {
                0
            } else if scaled > 10_000.0 {
                10_000
            } else {
                scaled as u16
            },
        }
    }

    pub fn as_fraction_f64(self) -> f64 {
        self.value as f64 / 10_000.0
    }

    pub fn as_u16(self) -> u16 {
        self.value
    }
}

impl fmt::Debug for ContributionBasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ContributionBasisPoints({})", self.value)
    }
}

impl fmt::Display for ContributionBasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for ContributionBasisPoints {
    fn clone(&self) -> Self {
        ContributionBasisPoints { value: self.value }
    }
}

impl Copy for ContributionBasisPoints {}

impl PartialEq for ContributionBasisPoints {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for ContributionBasisPoints {}

impl PartialOrd for ContributionBasisPoints {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ContributionBasisPoints {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for ContributionBasisPoints {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for ContributionBasisPoints {
    fn default() -> Self {
        ContributionBasisPoints { value: 0 }
    }
}

/// A percentage in the 0..=100 range used by admin input, as basis points
/// (10_000 == 100.00 %).
pub struct PercentBasisPoints {
    pub value: u16,
}

impl PercentBasisPoints {
    pub fn from_percent_f64(percent: f64) -> PercentBasisPoints {
        let scaled = (percent * 100.0).round();
        PercentBasisPoints {
            value: if scaled < 0.0 {
                0
            } else if scaled > 10_000.0 {
                10_000
            } else {
                scaled as u16
            },
        }
    }

    pub fn as_percent_f64(self) -> f64 {
        self.value as f64 / 100.0
    }

    pub fn as_u16(self) -> u16 {
        self.value
    }

    /// Converts the 0..=100 percentage into a resource contribution fraction.
    pub fn as_contribution(self) -> ContributionBasisPoints {
        ContributionBasisPoints { value: self.value }
    }
}

impl fmt::Debug for PercentBasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PercentBasisPoints({})", self.value)
    }
}

impl fmt::Display for PercentBasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for PercentBasisPoints {
    fn clone(&self) -> Self {
        PercentBasisPoints { value: self.value }
    }
}

impl Copy for PercentBasisPoints {}

impl PartialEq for PercentBasisPoints {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for PercentBasisPoints {}

impl PartialOrd for PercentBasisPoints {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PercentBasisPoints {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for PercentBasisPoints {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for PercentBasisPoints {
    fn default() -> Self {
        PercentBasisPoints { value: 0 }
    }
}

/// Observed network throughput of a node's links.
pub struct BandwidthKilobitsPerSecond {
    pub value: u64,
}

impl BandwidthKilobitsPerSecond {
    pub const ZERO: BandwidthKilobitsPerSecond = BandwidthKilobitsPerSecond { value: 0 };

    pub fn new(value: u64) -> BandwidthKilobitsPerSecond {
        BandwidthKilobitsPerSecond { value }
    }

    /// Megabits per second as `f64`.
    pub fn as_megabits_f64(self) -> f64 {
        self.value as f64 / 1000.0
    }

    pub fn as_u64(self) -> u64 {
        self.value
    }
}

impl fmt::Debug for BandwidthKilobitsPerSecond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BandwidthKilobitsPerSecond({})", self.value)
    }
}

impl fmt::Display for BandwidthKilobitsPerSecond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for BandwidthKilobitsPerSecond {
    fn clone(&self) -> Self {
        BandwidthKilobitsPerSecond { value: self.value }
    }
}

impl Copy for BandwidthKilobitsPerSecond {}

impl PartialEq for BandwidthKilobitsPerSecond {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for BandwidthKilobitsPerSecond {}

impl PartialOrd for BandwidthKilobitsPerSecond {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BandwidthKilobitsPerSecond {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for BandwidthKilobitsPerSecond {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for BandwidthKilobitsPerSecond {
    fn default() -> Self {
        BandwidthKilobitsPerSecond { value: 0 }
    }
}

/// A TCP or UDP port number.
pub struct PortNumber {
    pub value: u16,
}

impl PortNumber {
    pub const DEFAULT_COORDINATOR: PortNumber = PortNumber { value: 9000 };
    pub const DEFAULT_ADMIN_API: PortNumber = PortNumber { value: 9001 };
    pub const DEFAULT_DISCOVERY: PortNumber = PortNumber { value: 9002 };

    pub fn new(value: u16) -> PortNumber {
        PortNumber { value }
    }

    pub fn as_u16(self) -> u16 {
        self.value
    }

    pub fn as_u32(self) -> u32 {
        u32::from(self.value)
    }
}

impl fmt::Debug for PortNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PortNumber({})", self.value)
    }
}

impl fmt::Display for PortNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for PortNumber {
    fn clone(&self) -> Self {
        PortNumber { value: self.value }
    }
}

impl Copy for PortNumber {}

impl PartialEq for PortNumber {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for PortNumber {}

impl PartialOrd for PortNumber {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PortNumber {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for PortNumber {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for PortNumber {
    fn default() -> Self {
        PortNumber { value: 0 }
    }
}

/// Milliseconds since the process' monotonic clock origin.
pub struct TimestampMillis {
    pub value: i64,
}

impl TimestampMillis {
    pub const ZERO: TimestampMillis = TimestampMillis { value: 0 };

    pub fn new(value: i64) -> TimestampMillis {
        TimestampMillis { value }
    }

    pub fn as_i64(self) -> i64 {
        self.value
    }

    /// Signed distance to a later timestamp, clamped at zero.
    pub fn elapsed_until(self, later: TimestampMillis) -> ElapsedMillis {
        let delta = later.value - self.value;
        ElapsedMillis {
            value: if delta < 0 { 0 } else { delta },
        }
    }
}

impl fmt::Debug for TimestampMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TimestampMillis({})", self.value)
    }
}

impl fmt::Display for TimestampMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for TimestampMillis {
    fn clone(&self) -> Self {
        TimestampMillis { value: self.value }
    }
}

impl Copy for TimestampMillis {}

impl PartialEq for TimestampMillis {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for TimestampMillis {}

impl PartialOrd for TimestampMillis {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TimestampMillis {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for TimestampMillis {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for TimestampMillis {
    fn default() -> Self {
        TimestampMillis { value: 0 }
    }
}

/// A measured duration in milliseconds.
pub struct ElapsedMillis {
    pub value: i64,
}

impl ElapsedMillis {
    pub fn new(value: i64) -> ElapsedMillis {
        ElapsedMillis { value }
    }

    pub fn as_i64(self) -> i64 {
        self.value
    }
}

impl fmt::Debug for ElapsedMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ElapsedMillis({})", self.value)
    }
}

impl fmt::Display for ElapsedMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for ElapsedMillis {
    fn clone(&self) -> Self {
        ElapsedMillis { value: self.value }
    }
}

impl Copy for ElapsedMillis {}

impl PartialEq for ElapsedMillis {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for ElapsedMillis {}

impl PartialOrd for ElapsedMillis {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ElapsedMillis {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for ElapsedMillis {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for ElapsedMillis {
    fn default() -> Self {
        ElapsedMillis { value: 0 }
    }
}

/// An amount of RAM in mebibytes, the unit task requirements travel in on the
/// wire (`required_ram_mb` in the Zig task assignment payload).
pub struct RamMegabytes {
    pub value: u32,
}

impl RamMegabytes {
    pub const ZERO: RamMegabytes = RamMegabytes { value: 0 };

    pub fn new(value: u32) -> RamMegabytes {
        RamMegabytes { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn as_u64(self) -> u64 {
        u64::from(self.value)
    }

    pub fn from_kilobytes(kilobytes: RamKilobytes) -> RamMegabytes {
        RamMegabytes {
            value: (kilobytes.as_u64() / 1024) as u32,
        }
    }

    pub fn to_kilobytes(self) -> RamKilobytes {
        RamKilobytes::new(self.as_u64() * 1024)
    }

    pub fn as_megabytes_f64(self) -> f64 {
        f64::from(self.value)
    }
}

impl fmt::Debug for RamMegabytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RamMegabytes({} MB)", self.value)
    }
}

impl fmt::Display for RamMegabytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for RamMegabytes {
    fn clone(&self) -> Self {
        RamMegabytes { value: self.value }
    }
}

impl Copy for RamMegabytes {}

impl PartialEq for RamMegabytes {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for RamMegabytes {}

impl PartialOrd for RamMegabytes {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RamMegabytes {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for RamMegabytes {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for RamMegabytes {
    fn default() -> Self {
        RamMegabytes { value: 0 }
    }
}

/// How long a worker spent executing a task.
pub struct ExecutionMillis {
    pub value: u64,
}

impl ExecutionMillis {
    pub const ZERO: ExecutionMillis = ExecutionMillis { value: 0 };

    pub fn new(value: u64) -> ExecutionMillis {
        ExecutionMillis { value }
    }

    pub fn as_u64(self) -> u64 {
        self.value
    }
}

impl fmt::Debug for ExecutionMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ExecutionMillis({})", self.value)
    }
}

impl fmt::Display for ExecutionMillis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for ExecutionMillis {
    fn clone(&self) -> Self {
        ExecutionMillis { value: self.value }
    }
}

impl Copy for ExecutionMillis {}

impl PartialEq for ExecutionMillis {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for ExecutionMillis {}

impl PartialOrd for ExecutionMillis {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ExecutionMillis {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for ExecutionMillis {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for ExecutionMillis {
    fn default() -> Self {
        ExecutionMillis { value: 0 }
    }
}

/// A count of nodes.
pub struct NodeCount {
    pub value: u32,
}

impl NodeCount {
    pub fn new(value: u32) -> NodeCount {
        NodeCount { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn as_usize(self) -> usize {
        self.value as usize
    }

    pub fn increment(self) -> NodeCount {
        NodeCount {
            value: self.value.saturating_add(1),
        }
    }

    pub fn is_zero(self) -> bool {
        self.value == 0
    }
}

impl fmt::Debug for NodeCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeCount({})", self.value)
    }
}

impl fmt::Display for NodeCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for NodeCount {
    fn clone(&self) -> Self {
        NodeCount { value: self.value }
    }
}

impl Copy for NodeCount {}

impl PartialEq for NodeCount {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for NodeCount {}

impl PartialOrd for NodeCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for NodeCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for NodeCount {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for NodeCount {
    fn default() -> Self {
        NodeCount { value: 0 }
    }
}

/// A count of tasks.
pub struct TaskCount {
    pub value: u32,
}

impl TaskCount {
    pub fn new(value: u32) -> TaskCount {
        TaskCount { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn as_usize(self) -> usize {
        self.value as usize
    }
}

impl fmt::Debug for TaskCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskCount({})", self.value)
    }
}

impl fmt::Display for TaskCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for TaskCount {
    fn clone(&self) -> Self {
        TaskCount { value: self.value }
    }
}

impl Copy for TaskCount {}

impl PartialEq for TaskCount {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for TaskCount {}

impl PartialOrd for TaskCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TaskCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for TaskCount {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for TaskCount {
    fn default() -> Self {
        TaskCount { value: 0 }
    }
}

/// How many tasks a node has waiting.
pub struct TaskQueueDepth {
    pub value: u32,
}

impl TaskQueueDepth {
    pub fn new(value: u32) -> TaskQueueDepth {
        TaskQueueDepth { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn saturating_sub(self, other: TaskQueueDepth) -> TaskQueueDepth {
        TaskQueueDepth {
            value: self.value.saturating_sub(other.value),
        }
    }

    pub fn from_counts(total: TaskCount, active: ActiveTaskCount) -> TaskQueueDepth {
        TaskQueueDepth {
            value: total.value.saturating_sub(active.value),
        }
    }
}

impl fmt::Debug for TaskQueueDepth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskQueueDepth({})", self.value)
    }
}

impl fmt::Display for TaskQueueDepth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for TaskQueueDepth {
    fn clone(&self) -> Self {
        TaskQueueDepth { value: self.value }
    }
}

impl Copy for TaskQueueDepth {}

impl PartialEq for TaskQueueDepth {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for TaskQueueDepth {}

impl PartialOrd for TaskQueueDepth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TaskQueueDepth {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for TaskQueueDepth {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for TaskQueueDepth {
    fn default() -> Self {
        TaskQueueDepth { value: 0 }
    }
}

/// How many tasks a node is executing right now.
pub struct ActiveTaskCount {
    pub value: u32,
}

impl ActiveTaskCount {
    pub fn new(value: u32) -> ActiveTaskCount {
        ActiveTaskCount { value }
    }

    pub fn as_u32(self) -> u32 {
        self.value
    }

    pub fn as_u64(self) -> u64 {
        u64::from(self.value)
    }
}

impl fmt::Debug for ActiveTaskCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ActiveTaskCount({})", self.value)
    }
}

impl fmt::Display for ActiveTaskCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for ActiveTaskCount {
    fn clone(&self) -> Self {
        ActiveTaskCount { value: self.value }
    }
}

impl Copy for ActiveTaskCount {}

impl PartialEq for ActiveTaskCount {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for ActiveTaskCount {}

impl PartialOrd for ActiveTaskCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ActiveTaskCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for ActiveTaskCount {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for ActiveTaskCount {
    fn default() -> Self {
        ActiveTaskCount { value: 0 }
    }
}

/// A number of bytes: payload sizes, persisted record sizes.
pub struct ByteLength {
    pub value: u64,
}

impl ByteLength {
    pub fn new(value: u64) -> ByteLength {
        ByteLength { value }
    }

    pub fn from_usize(value: usize) -> ByteLength {
        ByteLength {
            value: value as u64,
        }
    }

    pub fn as_u64(self) -> u64 {
        self.value
    }

    pub fn as_usize(self) -> usize {
        self.value as usize
    }
}

impl fmt::Debug for ByteLength {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ByteLength({})", self.value)
    }
}

impl fmt::Display for ByteLength {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for ByteLength {
    fn clone(&self) -> Self {
        ByteLength { value: self.value }
    }
}

impl Copy for ByteLength {}

impl PartialEq for ByteLength {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for ByteLength {}

impl PartialOrd for ByteLength {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ByteLength {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for ByteLength {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for ByteLength {
    fn default() -> Self {
        ByteLength { value: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::ActiveTaskCount;
    use super::ContributionBasisPoints;
    use super::CpuCoreCount;
    use super::PercentBasisPoints;
    use super::RamKilobytes;
    use super::TaskCount;
    use super::TaskQueueDepth;
    use super::TimeoutMillis;
    use super::TimestampMillis;
    use super::UtilizationBasisPoints;

    #[test]
    fn ram_float_views_match_the_zig_arithmetic() {
        let thirty_two_gb = RamKilobytes::new(32 * 1024 * 1024);
        assert_eq!(thirty_two_gb.as_gigabytes_f64(), 32.0);
        assert_eq!(RamKilobytes::new(8 * 1024).as_megabytes_f64(), 8.0);
        assert_eq!(
            RamKilobytes::from_megabytes_f64(8192.0),
            RamKilobytes::new(8 * 1024 * 1024)
        );
    }

    #[test]
    fn contribution_scaling_truncates_like_int_from_float() {
        let cores = CpuCoreCount::new(8);
        let scaled = cores.scaled_by(ContributionBasisPoints::EIGHTY_PERCENT);
        assert_eq!(scaled, CpuCoreCount::new(6));
        let ram = RamKilobytes::new(32 * 1024 * 1024);
        // 32 GiB * 0.8 truncates to 25.6 GiB worth of kibibytes; the heartbeat
        // encoder recomputes the wire `f64` from total * fraction so the bytes
        // stay identical to the Zig encoder (see dcn-protocol's codec).
        assert_eq!(
            ram.scaled_by(ContributionBasisPoints::EIGHTY_PERCENT),
            RamKilobytes::new(26_843_545)
        );
        assert_eq!(
            ram.as_gigabytes_f64()
                * ContributionBasisPoints::EIGHTY_PERCENT.as_fraction_f64(),
            25.6
        );
    }

    #[test]
    fn utilisation_and_percent_conversions_round_trip() {
        let utilisation = UtilizationBasisPoints::from_percent_f64(45.5);
        assert_eq!(utilisation.as_u32(), 4550);
        assert_eq!(utilisation.as_percent_f64(), 45.5);
        assert_eq!(PercentBasisPoints::from_percent_f64(80.0).as_u16(), 8000);
        assert_eq!(
            ContributionBasisPoints::from_fraction_f64(0.8).as_u16(),
            8000
        );
    }

    #[test]
    fn timeouts_and_elapsed_intervals_compare() {
        let started = TimestampMillis::new(1000);
        let now = TimestampMillis::new(6500);
        let elapsed = started.elapsed_until(now);
        assert_eq!(elapsed.as_i64(), 5500);
        assert!(TimeoutMillis::new(5000).exceeded_by(elapsed));
        assert!(!TimeoutMillis::new(6000).exceeded_by(elapsed));
    }

    #[test]
    fn queue_depth_is_derived_from_counts() {
        let depth = TaskQueueDepth::from_counts(TaskCount::new(7), ActiveTaskCount::new(2));
        assert_eq!(depth.as_u32(), 5);
    }

    #[test]
    fn ram_ratio_is_clamped_to_a_whole() {
        let used = RamKilobytes::new(9 * 1024);
        let capacity = RamKilobytes::new(8 * 1024);
        assert_eq!(used.ratio_basis_points(capacity), 10_000);
        assert_eq!(used.ratio_basis_points(RamKilobytes::ZERO), 0);
    }
}
