//! UDP discovery responder.

use std::thread;
use std::time::Duration;

use dcn_base::measures::PortNumber;
use dcn_protocol::messages::DiscoveryStateReport;
use dcn_protocol::serialization::MessageCodec;
use dcn_transport::DiscoveryTransport;
use dcn_transport::DiscoveryTransportError;

use crate::coordinator::Coordinator;

pub fn run(coordinator: Coordinator, port: u16) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let transport = match DiscoveryTransport::bind(PortNumber::new(port)) {
        Ok(transport) => transport,
        Err(error) => {
            logger.warn(format_args!("discovery bind failed: {}", error.message()));
            return;
        }
    };
    loop {
        match transport.receive_beacon() {
            Ok(Some(beacon)) => {
                logger.info(format_args!(
                    "discovery beacon from {} at {}",
                    beacon.node_id, beacon.from
                ));
                let snapshot = coordinator.state.node_snapshot();
                let tasks = coordinator.state.task_snapshot();
                let report = DiscoveryStateReport::new(
                    dcn_base::measures::NodeCount::new(snapshot.len() as u32),
                    dcn_base::measures::NodeCount::new(snapshot.alive_count() as u32),
                    dcn_base::measures::TaskCount::new(tasks.len() as u32),
                    coordinator.now(),
                );
                let payload = MessageCodec::encode_discovery_state(&report);
                if let Err(error) = transport.send_to(payload.as_slice(), beacon.from) {
                    logger.warn(format_args!(
                        "discovery reply to {} failed: {}",
                        beacon.from,
                        error.message()
                    ));
                }
            }
            Ok(None) => {}
            Err(DiscoveryTransportError::Io { .. }) => {}
            Err(error) => {
                logger.warn(format_args!("discovery error: {}", error.message()));
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
}
