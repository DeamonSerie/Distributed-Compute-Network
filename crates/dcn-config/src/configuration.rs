//! The configuration record and its defaults.
//!
//! Zig's `Config` carried `contribution_percentage` as an `f64`; here it is
//! `ContributionBasisPoints`, and the millisecond fields are their measure
//! types. The defaults are the ones `Config.loadDefault` used.

use std::fmt;

use dcn_base::constants::DEFAULT_ADMIN_PORT;
use dcn_base::constants::DEFAULT_CONTRIBUTION_PERCENT;
use dcn_base::constants::DEFAULT_COORDINATOR_PORT;
use dcn_base::constants::DEFAULT_DISCOVERY_PORT;
use dcn_base::constants::DEFAULT_NODE_ID;
use dcn_base::constants::DEFAULT_PERSIST_DIRECTORY;
use dcn_base::constants::HEARTBEAT_INTERVAL_MS;
use dcn_base::constants::HEARTBEAT_TIMEOUT_MS;
use dcn_base::constants::WORKER_EXECUTOR_THREADS;
use dcn_base::ids::NodeId;
use dcn_base::measures::ContributionBasisPoints;
use dcn_base::measures::IntervalMillis;
use dcn_base::measures::PortNumber;
use dcn_base::measures::TimeoutMillis;
use dcn_base::network::HostName;
use dcn_base::roles::ProcessRole;

/// A complete runtime configuration.
pub struct Configuration {
    pub role: ProcessRole,
    pub listen_port: PortNumber,
    pub coordinator_host: HostName,
    pub coordinator_port: PortNumber,
    pub node_id: NodeId,
    pub contribution: ContributionBasisPoints,
    pub heartbeat_interval: IntervalMillis,
    pub heartbeat_timeout: TimeoutMillis,
    /// TCP port the admin HTTP API binds to. Present in the Zig constants and
    /// now actually served.
    pub admin_port: PortNumber,
    /// UDP port used for discovery beacons.
    pub discovery_port: PortNumber,
    /// Directory persisted tasks and snapshots live in.
    pub persist_directory: HostName,
    /// Worker executor thread count.
    pub executor_threads: usize,
}

impl Configuration {
    /// `Config.loadDefault`.
    pub fn defaults() -> Configuration {
        Configuration {
            role: ProcessRole::Worker,
            listen_port: PortNumber::new(DEFAULT_COORDINATOR_PORT),
            coordinator_host: HostName::localhost(),
            coordinator_port: PortNumber::new(DEFAULT_COORDINATOR_PORT),
            node_id: NodeId::from_text(DEFAULT_NODE_ID),
            contribution: ContributionBasisPoints::new(DEFAULT_CONTRIBUTION_PERCENT),
            heartbeat_interval: IntervalMillis::new(HEARTBEAT_INTERVAL_MS),
            heartbeat_timeout: TimeoutMillis::new(HEARTBEAT_TIMEOUT_MS),
            admin_port: PortNumber::new(DEFAULT_ADMIN_PORT),
            discovery_port: PortNumber::new(DEFAULT_DISCOVERY_PORT),
            persist_directory: HostName::new(String::from(DEFAULT_PERSIST_DIRECTORY)),
            executor_threads: WORKER_EXECUTOR_THREADS,
        }
    }

    pub fn for_role(role: ProcessRole) -> Configuration {
        let mut configuration = Configuration::defaults();
        configuration.role = role;
        configuration
    }

    pub fn is_coordinator(&self) -> bool {
        self.role == ProcessRole::Coordinator
    }

    pub fn is_worker(&self) -> bool {
        self.role == ProcessRole::Worker
    }

    pub fn is_admin(&self) -> bool {
        self.role == ProcessRole::Admin
    }

    pub fn persist_path(&self) -> String {
        self.persist_directory.as_str().to_string()
    }

    pub fn coordinator_address(&self) -> String {
        let mut address = self.coordinator_host.as_str().to_string();
        address.push(':');
        address.push_str(self.coordinator_port.as_u16().to_string().as_str());
        address
    }
}

impl fmt::Debug for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Configuration")
            .field("role", &self.role)
            .field("listen_port", &self.listen_port)
            .field("coordinator_host", &self.coordinator_host)
            .field("coordinator_port", &self.coordinator_port)
            .field("node_id", &self.node_id)
            .field("contribution", &self.contribution)
            .field("heartbeat_interval", &self.heartbeat_interval)
            .field("heartbeat_timeout", &self.heartbeat_timeout)
            .field("admin_port", &self.admin_port)
            .field("discovery_port", &self.discovery_port)
            .field("persist_directory", &self.persist_directory)
            .field("executor_threads", &self.executor_threads)
            .finish()
    }
}

impl Clone for Configuration {
    fn clone(&self) -> Self {
        Configuration {
            role: self.role,
            listen_port: self.listen_port,
            coordinator_host: self.coordinator_host.clone(),
            coordinator_port: self.coordinator_port,
            node_id: self.node_id.clone(),
            contribution: self.contribution,
            heartbeat_interval: self.heartbeat_interval,
            heartbeat_timeout: self.heartbeat_timeout,
            admin_port: self.admin_port,
            discovery_port: self.discovery_port,
            persist_directory: self.persist_directory.clone(),
            executor_threads: self.executor_threads,
        }
    }
}

impl PartialEq for Configuration {
    fn eq(&self, other: &Self) -> bool {
        self.role == other.role
            && self.listen_port == other.listen_port
            && self.coordinator_host == other.coordinator_host
            && self.coordinator_port == other.coordinator_port
            && self.node_id == other.node_id
            && self.contribution == other.contribution
            && self.heartbeat_interval == other.heartbeat_interval
            && self.heartbeat_timeout == other.heartbeat_timeout
            && self.admin_port == other.admin_port
            && self.discovery_port == other.discovery_port
            && self.persist_directory == other.persist_directory
            && self.executor_threads == other.executor_threads
    }
}

impl Eq for Configuration {}

impl std::hash::Hash for Configuration {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.role.hash(state);
        self.listen_port.hash(state);
        self.coordinator_host.hash(state);
        self.coordinator_port.hash(state);
        self.node_id.hash(state);
        self.contribution.hash(state);
        self.heartbeat_interval.hash(state);
        self.heartbeat_timeout.hash(state);
        self.admin_port.hash(state);
        self.discovery_port.hash(state);
        self.persist_directory.hash(state);
        self.executor_threads.hash(state);
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Configuration::defaults()
    }
}
