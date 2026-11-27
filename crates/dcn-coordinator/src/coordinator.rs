//! Shared coordinator state.

use std::fmt;
use std::sync::Arc;

use dcn_auth::AuthTokenStore;
use dcn_base::measures::TimestampMillis;
use dcn_config::Configuration;
use dcn_metrics::MetricsAggregator;
use dcn_persistence::TaskStore;
use dcn_runtime::clock::MonotonicClock;
use dcn_runtime::locking::Lock;
use dcn_scheduler::Scheduler;
use dcn_state::NetworkState;
use crate::error::CoordinatorError;
use dcn_model::task::TargetSelection;
use dcn_transport::ConnectionRegistry;

/// The coordinator's shared state, handed to every connection handler.
pub struct Coordinator {
    pub config: Configuration,
    pub state: Arc<NetworkState>,
    pub registry: ConnectionRegistry,
    pub scheduler: Scheduler,
    pub store: TaskStore,
    pub auth: AuthTokenStore,
    pub clock: MonotonicClock,
    pub metrics: MetricsAggregator,
    /// The default placement restriction applied to queued tasks, set by the
    /// admin `set-targets` command. `AnyNode` means unrestricted. Shared across
    /// every handler clone.
    pub targets: std::sync::Arc<Lock<TargetSelection>>,
}

impl Coordinator {
    pub fn new(config: Configuration) -> Coordinator {
        let persist_dir = config.persist_directory.as_str().to_string();
        let store = TaskStore::new(persist_dir.as_str());
        if let Err(error) = store.ensure_directory() {
            dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator)
                .warn(format_args!(
                    "could not create persist directory {}: {}",
                    persist_dir,
                    error.message()
                ));
        }
        Coordinator {
            config,
            state: Arc::new(NetworkState::new()),
            registry: ConnectionRegistry::new(),
            scheduler: Scheduler,
            store,
            auth: AuthTokenStore::disabled(),
            clock: MonotonicClock::default(),
            metrics: MetricsAggregator,
            targets: std::sync::Arc::new(Lock::new(TargetSelection::AnyNode)),
        }
    }

    pub fn now(&self) -> TimestampMillis {
        self.clock.now()
    }

    /// The current default placement restriction.
    pub fn compute_targets(&self) -> TargetSelection {
        self.targets.lock().clone()
    }

    /// Sets the default placement restriction and applies it to every queued
    /// task, returning how many tasks were updated.
    pub fn set_compute_targets(&self, selection: TargetSelection) -> usize {
        let applied = self.state.set_queued_task_targets(&selection);
        *self.targets.lock() = selection;
        applied
    }

    /// Loads previously persisted tasks into the state store.
    pub fn load_persisted_tasks(&self) {
        let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
        match self.store.load_all_tasks() {
            Ok(tasks) => {
                for task in tasks.into_iter() {
                    if let Err(error) = self.state.add_task(task) {
                        logger.warn(format_args!("could not reload persisted task: {}", error.message()));
                    }
                }
            }
            Err(error) => {
                logger.warn(format_args!("could not load persisted tasks: {}", error.message()));
            }
        }
    }
}

impl fmt::Debug for Coordinator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Coordinator")
            .field("config", &self.config)
            .field("nodes", &self.state.node_count())
            .field("tasks", &self.state.task_count())
            .field("targets", &self.targets)
            .finish()
    }
}

impl Clone for Coordinator {
    fn clone(&self) -> Self {
        Coordinator {
            config: self.config.clone(),
            state: self.state.clone(),
            registry: self.registry.clone(),
            scheduler: self.scheduler,
            store: self.store.clone(),
            auth: self.auth.clone(),
            clock: self.clock,
            metrics: self.metrics,
            targets: std::sync::Arc::clone(&self.targets),
        }
    }
}

/// Entry point used by `bin/dcn`.
pub fn run_coordinator(config: Configuration) -> std::result::Result<(), CoordinatorError> {
    let coordinator = Coordinator::new(config.clone());
    coordinator.load_persisted_tasks();

    // Bind the TCP listener.
    let address = format!("0.0.0.0:{}", config.listen_port.as_u16());
    let listener = std::net::TcpListener::bind(address.as_str())
        .map_err(|error| CoordinatorError::BindFailed {
            detail: error.to_string(),
        })?;
    dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator).info(
        format_args!("Coordinator listening on {}", address),
    );

    // Start the admin HTTP API in a background thread.
    let http_coordinator = coordinator.clone();
    let http_port = config.admin_port.as_u16();
    std::thread::spawn(move || {
        crate::http_api::serve(http_coordinator, http_port);
    });

    // Start the UDP discovery responder in a background thread.
    let discovery_coordinator = coordinator.clone();
    let discovery_port = config.discovery_port.as_u16();
    std::thread::spawn(move || {
        crate::discovery_service::run(discovery_coordinator, discovery_port);
    });

    // Start the maintenance loop in a background thread.
    let maintenance_coordinator = coordinator.clone();
    std::thread::spawn(move || {
        crate::maintenance::run(maintenance_coordinator);
    });

    // Accept loop (blocking).
    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
            let handler_coordinator = coordinator.clone();
            std::thread::spawn(move || {
                crate::handlers::handle_connection(handler_coordinator, stream);
            });
        }
            Err(error) => {
                dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator)
                    .warn(format_args!("accept failed: {}", error));
            }
        }
    }
    Ok(())
}
