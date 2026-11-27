//! UDP discovery announcer.
//!
//! The worker keeps a separate, unprivileged UDP socket alive and periodically
//! broadcasts a discovery beacon. The coordinator answers on the same socket
//! with a `DiscoveryStateReport`, which this loop logs. This is the pnet/raw
//! free half of the discovery design; TCP remains the control plane.

use std::net::SocketAddr;
use std::thread;
use std::time::Duration;

use dcn_config::Configuration;
use dcn_protocol::messages::DiscoveryStateReport;
use dcn_transport::DiscoveryBeacon;
use dcn_transport::DiscoveryTransport;

/// How often a worker re-announces itself.
const BEACON_INTERVAL: Duration = Duration::from_millis(5000);

pub fn run_beacon_loop(config: Configuration) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Worker);
    let transport = match DiscoveryTransport::bind_ephemeral(config.discovery_port) {
        Ok(transport) => transport,
        Err(error) => {
            logger.warn(format_args!("beacon socket unavailable: {}", error.message()));
            return;
        }
    };
    // Sending straight to loopback as well keeps discovery working on a single
    // host where the broadcast route may be absent (containers, CI).
    let loopback_target = SocketAddr::from(([127, 0, 0, 1], config.discovery_port.as_u16()));
    loop {
        let beacon = DiscoveryBeacon::new(config.node_id.clone());
        if let Err(error) = transport.send_beacon(&config.node_id) {
            logger.warn(format_args!("beacon broadcast failed: {}", error.message()));
        }
        if let Err(error) = transport.send_to(beacon.to_bytes().as_slice(), loopback_target) {
            logger.warn(format_args!("beacon loopback failed: {}", error.message()));
        }

        match transport.receive_datagram() {
            Ok(Some(datagram)) => {
                let text = String::from_utf8_lossy(datagram.bytes.as_slice());
                match DiscoveryStateReport::from_json_text(text.as_ref()) {
                    Ok(report) => logger.info(format_args!(
                        "discovery reply from {}: {} nodes ({} alive), {} tasks",
                        datagram.from,
                        report.node_count.as_u32(),
                        report.alive_count.as_u32(),
                        report.task_count.as_u32(),
                    )),
                    Err(_) => logger.warn(format_args!(
                        "malformed discovery reply from {}",
                        datagram.from
                    )),
                }
            }
            Ok(None) => {}
            Err(error) => {
                logger.warn(format_args!("beacon receive failed: {}", error.message()));
            }
        }
        thread::sleep(BEACON_INTERVAL);
    }
}
