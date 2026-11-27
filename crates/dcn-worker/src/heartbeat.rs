//! Heartbeat sender loop.
//!
//! One TCP connection carries both directions: the main worker loop reads
//! assignments and acknowledgements while this loop only writes heartbeats.
//! The stream is shared through an `Arc<Mutex<_>>` so the two never read from
//! the same socket concurrently.

use std::net::TcpStream;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use dcn_base::ids::SenderId;
use dcn_base::measures::TimestampMillis;
use dcn_base::message_type::MessageType;
use dcn_config::Configuration;
use dcn_protocol::messages::HeartbeatReport;
use dcn_protocol::messages::MessageEnvelope;
use dcn_protocol::serialization::MessageCodec;
use dcn_transport::tcp::TcpStreamIO;

use crate::monitor::ResourceMonitor;

/// Wall-clock milliseconds since the Unix epoch, the timestamp the wire uses.
pub fn now_millis() -> TimestampMillis {
    TimestampMillis::new(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as i64)
            .unwrap_or(0),
    )
}

/// Writes a heartbeat every `heartbeat_interval` until the connection drops.
pub fn run_heartbeat_loop(
    config: &Configuration,
    monitor: &ResourceMonitor,
    stream: Arc<Mutex<TcpStream>>,
) {
    let node_id = config.node_id.clone();
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Worker);
    let interval = Duration::from_millis(config.heartbeat_interval.as_u64());
    loop {
        let now = now_millis();
        let metrics = monitor.sample_metrics(node_id.clone(), now);
        let resources = monitor.advertised_resources(node_id.clone());
        let report = HeartbeatReport::new(node_id.clone(), resources, metrics.clone());
        let payload = MessageCodec::encode_heartbeat(&report);
        let envelope = MessageEnvelope::new(
            MessageType::Heartbeat,
            SenderId::from_text(node_id.as_text().as_str()),
            metrics.timestamp,
            payload,
        );
        let encoded = MessageCodec::encode_envelope(&envelope);
        let sent = match stream.lock() {
            Ok(mut guard) => TcpStreamIO::write_frame(&mut guard, &encoded).is_ok(),
            Err(_) => false,
        };
        if !sent {
            logger.warn(format_args!("heartbeat could not be sent; stopping"));
            return;
        }
        thread::sleep(interval);
    }
}
