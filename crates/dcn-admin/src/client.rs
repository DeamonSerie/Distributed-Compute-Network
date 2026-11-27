//! Coordinator client for the admin console.

use std::net::TcpStream;

use dcn_base::bytes::BytePayload;
use dcn_base::ids::SenderId;
use dcn_base::measures::TimestampMillis;
use dcn_base::message_type::MessageType;
use dcn_protocol::messages::MessageEnvelope;
use dcn_protocol::serialization::MessageCodec;
use dcn_transport::tcp::TcpStreamIO;

use crate::error::AdminError;

/// A client connection to the coordinator.
pub struct CoordinatorClient {
    pub host: String,
    pub port: u16,
    pub stream: Option<TcpStream>,
}

impl CoordinatorClient {
    pub fn new(host: &str, port: u16) -> CoordinatorClient {
        CoordinatorClient {
            host: host.to_string(),
            port,
            stream: None,
        }
    }

    pub fn connect(&mut self) -> std::result::Result<(), AdminError> {
        let address = format!("{}:{}", self.host, self.port);
        let stream = TcpStream::connect(address.as_str())?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
    }

    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }

    pub fn send_command(&mut self, command: &str) -> std::result::Result<String, AdminError> {
        let stream = self.stream.as_mut().ok_or(AdminError::NotConnected)?;
        let message = MessageEnvelope::new(
            MessageType::AdminCommand,
            SenderId::from_text("admin-cli"),
            TimestampMillis::new(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0),
            ),
            BytePayload::from_slice(command.as_bytes()),
        );
        let encoded = MessageCodec::encode_envelope(&message);
        TcpStreamIO::write_frame(stream, &encoded)?;

        // Read response.
        let response_frame = TcpStreamIO::read_frame(stream)?;
        let response_envelope = MessageCodec::decode_envelope(&response_frame)?;
        let reply = MessageCodec::decode_admin_reply(&response_envelope.payload)?;
        Ok(reply.as_str().into_owned())
    }

    pub fn list_nodes(&mut self) -> std::result::Result<String, AdminError> {
        self.send_command("list-nodes")
    }

    pub fn get_status(&mut self) -> std::result::Result<String, AdminError> {
        self.send_command("status")
    }

    pub fn get_metrics(&mut self) -> std::result::Result<String, AdminError> {
        self.send_command("metrics")
    }

    pub fn get_tasks(&mut self) -> std::result::Result<String, AdminError> {
        self.send_command("tasks")
    }

    pub fn set_node_limit(&mut self, node_id: &str, percentage: f64) -> std::result::Result<String, AdminError> {
        self.send_command(&format!("set-limit {} {}", node_id, percentage))
    }

    pub fn set_compute_targets(
        &mut self,
        targets: &[&str],
    ) -> std::result::Result<String, AdminError> {
        let mut command = String::from("set-targets");
        for target in targets {
            command.push(' ');
            command.push_str(target);
        }
        self.send_command(&command)
    }

    pub fn cancel_task(&mut self, task_id: &str) -> std::result::Result<String, AdminError> {
        self.send_command(&format!("cancel-task {}", task_id))
    }

    pub fn get_node_metrics(&mut self, node_id: &str) -> std::result::Result<String, AdminError> {
        self.send_command(&format!("node-metrics {}", node_id))
    }
}

/// Connect with retry.
pub fn connect_with_retry(host: &str, port: u16, max_retries: u32) -> std::result::Result<CoordinatorClient, AdminError> {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Admin);
    let mut client = CoordinatorClient::new(host, port);
    let mut attempt = 0u32;
    while attempt < max_retries {
        match client.connect() {
            Ok(()) => return Ok(client),
            Err(error) => {
                attempt += 1;
                logger.warn(format_args!("connection attempt {} failed: {}", attempt, error.message()));
                if attempt < max_retries {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
            }
        }
    }
    Err(AdminError::ConnectionFailed {
        detail: String::from("could not connect to coordinator"),
    })
}

impl std::fmt::Debug for CoordinatorClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CoordinatorClient")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("connected", &self.is_connected())
            .finish()
    }
}

impl Clone for CoordinatorClient {
    fn clone(&self) -> Self {
        CoordinatorClient {
            host: self.host.clone(),
            port: self.port,
            stream: None,
        }
    }
}

impl PartialEq for CoordinatorClient {
    fn eq(&self, other: &Self) -> bool {
        self.host == other.host && self.port == other.port
    }
}

impl Eq for CoordinatorClient {}

impl std::hash::Hash for CoordinatorClient {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.host.hash(state);
        self.port.hash(state);
    }
}

impl Default for CoordinatorClient {
    fn default() -> Self {
        CoordinatorClient::new("127.0.0.1", 9000)
    }
}
