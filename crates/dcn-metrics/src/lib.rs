//! Metrics aggregation, transcribed from `coordinator/metrics.zig`.
//!
//! The Zig collector kept a history ring and averaged over alive nodes. Here
//! the aggregator is pure: it takes a node snapshot and a task snapshot and
//! returns the aggregate, so the coordinator can call it on every tick without
//! allocating. Bandwidth is the sum of each node's reported link bandwidth
//! (populated by `dcn-transport`'s pnet-backed sampler), replacing the
//! hardcoded `node_count * 100.0` the Zig code used.

pub mod aggregator;
pub mod error;

pub use aggregator::MetricsAggregator;
pub use aggregator::NodeMetrics;
pub use error::MetricsError;
