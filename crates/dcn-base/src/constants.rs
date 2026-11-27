//! Protocol and deployment constants, transcribed from
//! `src/protocol/constants.zig`.

/// Largest framed payload accepted on the wire (1 MiB).
pub const MAX_MESSAGE_SIZE: usize = 1024 * 1024;

/// Bytes of the length prefix in front of every frame.
pub const FRAME_LENGTH_PREFIX_SIZE: usize = 4;

/// TCP port the coordinator listens on.
pub const DEFAULT_COORDINATOR_PORT: u16 = 9000;

/// TCP port of the admin HTTP API.
pub const DEFAULT_ADMIN_PORT: u16 = 9001;

/// UDP port used for node discovery beacons.
pub const DEFAULT_DISCOVERY_PORT: u16 = 9002;

/// A node is marked dead after this long without a heartbeat.
pub const HEARTBEAT_TIMEOUT_MS: u64 = 5000;

/// How often a worker sends a heartbeat.
pub const HEARTBEAT_INTERVAL_MS: u64 = 2000;

/// How often the coordinator samples cluster metrics.
pub const METRICS_COLLECTION_INTERVAL_MS: u64 = 1000;

/// How often the maintenance loop runs dead-node cleanup.
pub const MAINTENANCE_INTERVAL_MS: u64 = 5000;

/// Documented cluster size limits from the Zig constants module.
pub const MAX_NODES: usize = 256;

/// Documented task queue limit from the Zig constants module.
pub const MAX_TASKS: usize = 10_000;

/// Size of the admin console input buffer.
pub const MESSAGE_BUFFER_SIZE: usize = 256;

/// Buffer size for the JSON payloads the discovery exchange carries.
pub const MAX_JSON_PAYLOAD_SIZE: usize = 4096;

/// Number of tasks a worker executes concurrently.
pub const WORKER_EXECUTOR_THREADS: usize = 2;

/// Number of metrics samples kept per node in the history ring.
pub const METRICS_HISTORY_CAPACITY: usize = 600;

/// Default per-node resource contribution used when configuration is absent.
pub const DEFAULT_CONTRIBUTION_PERCENT: u16 = 8000;

/// Node id used when configuration names none.
pub const DEFAULT_NODE_ID: &str = "default-node";

/// The identity the coordinator puts in the envelope of messages it sends.
pub const COORDINATOR_SENDER_NAME: &str = "coordinator";

/// The identity the admin console puts in the envelope of messages it sends.
pub const ADMIN_CLIENT_SENDER_NAME: &str = "admin-cli";

/// Directory task state is persisted into.
pub const DEFAULT_PERSIST_DIRECTORY: &str = "persist";

/// Name of the discovery beacon magic value, used by packet filters.
pub const DISCOVERY_BEACON_MAGIC: &[u8; 4] = b"DCN1";

#[cfg(test)]
mod tests {
    use super::DEFAULT_COORDINATOR_PORT;
    use super::FRAME_LENGTH_PREFIX_SIZE;
    use super::MAX_MESSAGE_SIZE;

    #[test]
    fn constants_match_the_zig_protocol_module() {
        assert_eq!(MAX_MESSAGE_SIZE, 1024 * 1024);
        assert_eq!(DEFAULT_COORDINATOR_PORT, 9000);
        assert_eq!(FRAME_LENGTH_PREFIX_SIZE, 4);
    }
}
