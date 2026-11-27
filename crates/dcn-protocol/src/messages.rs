//! The message payload types of the v1 protocol.
//!
//! `messages.zig` declared these as loose structs over `[]u8`/`f64`. Each is a
//! nominal type here, composed from the `dcn-model` domain types so the payload
//! and the domain cannot disagree about the shape of a node or a task.

use std::fmt;

use dcn_base::bytes::BytePayload;
use dcn_base::bytes::ByteString;
use dcn_base::ids::NodeId;
use dcn_base::ids::SenderId;
use dcn_base::ids::TaskId;
use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::ExecutionMillis;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::NodeCount;
use dcn_base::measures::RamMegabytes;
use dcn_base::measures::TaskCount;
use dcn_base::measures::TimeoutMillis;
use dcn_base::measures::TimestampMillis;
use dcn_base::message_type::MessageType;
use dcn_base::task_status::TaskStatus;
use dcn_codec::json::JsonObject;
use dcn_codec::json::JsonParseError;
use dcn_codec::json::JsonParser;
use dcn_codec::json::JsonValue;
use dcn_codec::json::JsonWriter;
use dcn_model::metrics::SystemMetrics;
use dcn_model::requirements::TaskResourceRequirements;
use dcn_model::resources::NodeResources;

/// A complete, unframed protocol message.
pub struct MessageEnvelope {
    pub message_type: MessageType,
    pub sender_id: SenderId,
    pub timestamp: TimestampMillis,
    pub payload: BytePayload,
}

impl MessageEnvelope {
    pub fn new(
        message_type: MessageType,
        sender_id: SenderId,
        timestamp: TimestampMillis,
        payload: BytePayload,
    ) -> MessageEnvelope {
        MessageEnvelope {
            message_type,
            sender_id,
            timestamp,
            payload,
        }
    }

    pub fn heartbeat_ack(&self) -> bool {
        self.message_type == MessageType::HeartbeatResponse
    }
}

impl fmt::Debug for MessageEnvelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageEnvelope")
            .field("message_type", &self.message_type)
            .field("sender_id", &self.sender_id)
            .field("timestamp", &self.timestamp)
            .field("payload", &self.payload)
            .finish()
    }
}

impl Clone for MessageEnvelope {
    fn clone(&self) -> Self {
        MessageEnvelope {
            message_type: self.message_type,
            sender_id: self.sender_id.clone(),
            timestamp: self.timestamp,
            payload: self.payload.clone(),
        }
    }
}

impl PartialEq for MessageEnvelope {
    fn eq(&self, other: &Self) -> bool {
        self.message_type == other.message_type
            && self.sender_id == other.sender_id
            && self.timestamp == other.timestamp
            && self.payload == other.payload
    }
}

impl Eq for MessageEnvelope {}

impl std::hash::Hash for MessageEnvelope {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message_type.hash(state);
        self.sender_id.hash(state);
        self.timestamp.hash(state);
        self.payload.hash(state);
    }
}

impl Default for MessageEnvelope {
    fn default() -> Self {
        MessageEnvelope {
            message_type: MessageType::default(),
            sender_id: SenderId::default(),
            timestamp: TimestampMillis::default(),
            payload: BytePayload::default(),
        }
    }
}

/// The heartbeat payload: what a worker is and how it is doing.
///
/// Only the node id, four resource fields, the contribution, the priority and
/// four metric fields travel: exactly the fields `encodeHeartbeat` wrote.
pub struct HeartbeatReport {
    pub node_id: NodeId,
    pub resources: NodeResources,
    pub metrics: SystemMetrics,
}

impl HeartbeatReport {
    pub fn new(node_id: NodeId, resources: NodeResources, metrics: SystemMetrics) -> HeartbeatReport {
        HeartbeatReport {
            node_id,
            resources,
            metrics,
        }
    }
}

impl fmt::Debug for HeartbeatReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HeartbeatReport")
            .field("node_id", &self.node_id)
            .field("resources", &self.resources)
            .field("metrics", &self.metrics)
            .finish()
    }
}

impl Clone for HeartbeatReport {
    fn clone(&self) -> Self {
        HeartbeatReport {
            node_id: self.node_id.clone(),
            resources: self.resources.clone(),
            metrics: self.metrics.clone(),
        }
    }
}

impl PartialEq for HeartbeatReport {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
            && self.resources == other.resources
            && self.metrics == other.metrics
    }
}

impl Eq for HeartbeatReport {}

impl std::hash::Hash for HeartbeatReport {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.resources.hash(state);
        self.metrics.hash(state);
    }
}

impl Default for HeartbeatReport {
    fn default() -> Self {
        HeartbeatReport {
            node_id: NodeId::default(),
            resources: NodeResources::default(),
            metrics: SystemMetrics::default(),
        }
    }
}

/// The acknowledgement the coordinator returns for a heartbeat.
///
/// The payload is the literal text `ack:<node_id>`, as Zig built it with
/// `allocPrint`.
pub struct HeartbeatAcknowledgement {
    pub node_id: NodeId,
}

impl HeartbeatAcknowledgement {
    pub fn new(node_id: NodeId) -> HeartbeatAcknowledgement {
        HeartbeatAcknowledgement { node_id }
    }

    pub fn to_text(&self) -> String {
        let mut text = String::from("ack:");
        text.push_str(self.node_id.as_text().as_str());
        text
    }

    pub fn parse(text: &str) -> Option<HeartbeatAcknowledgement> {
        let remainder = text.strip_prefix("ack:")?;
        if remainder.is_empty() {
            return None;
        }
        Some(HeartbeatAcknowledgement {
            node_id: NodeId::from_text(remainder),
        })
    }

    pub fn can_be_written(self) -> bool {
        true
    }
}

impl fmt::Debug for HeartbeatAcknowledgement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HeartbeatAcknowledgement({})", self.to_text())
    }
}

impl Clone for HeartbeatAcknowledgement {
    fn clone(&self) -> Self {
        HeartbeatAcknowledgement {
            node_id: self.node_id.clone(),
        }
    }
}

impl PartialEq for HeartbeatAcknowledgement {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
    }
}

impl Eq for HeartbeatAcknowledgement {}

impl std::hash::Hash for HeartbeatAcknowledgement {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
    }
}

impl Default for HeartbeatAcknowledgement {
    fn default() -> Self {
        HeartbeatAcknowledgement {
            node_id: NodeId::default(),
        }
    }
}

/// The task requirements as they travel on the wire: mebibytes, not kibibytes.
///
/// Zig declared this as an anonymous `struct { cpu_cores: u32, gpu_devices:
/// u32, ram_mb: u32 }` nested in `TaskAssignmentMessage`; it is a named type of
/// its own here.
pub struct TaskRequestResources {
    pub cpu_cores: CpuCoreCount,
    pub gpu_devices: GpuDeviceCount,
    pub ram_megabytes: RamMegabytes,
}

impl TaskRequestResources {
    pub fn new(
        cpu_cores: CpuCoreCount,
        gpu_devices: GpuDeviceCount,
        ram_megabytes: RamMegabytes,
    ) -> TaskRequestResources {
        TaskRequestResources {
            cpu_cores,
            gpu_devices,
            ram_megabytes,
        }
    }

    pub fn from_requirements(requirements: &TaskResourceRequirements) -> TaskRequestResources {
        TaskRequestResources {
            cpu_cores: requirements.cpu_cores,
            gpu_devices: requirements.gpu_devices,
            ram_megabytes: RamMegabytes::from_kilobytes(requirements.ram),
        }
    }

    pub fn to_requirements(&self) -> TaskResourceRequirements {
        TaskResourceRequirements::new(
            self.cpu_cores,
            self.gpu_devices,
            self.ram_megabytes.to_kilobytes(),
        )
    }
}

impl fmt::Debug for TaskRequestResources {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskRequestResources")
            .field("cpu_cores", &self.cpu_cores)
            .field("gpu_devices", &self.gpu_devices)
            .field("ram_megabytes", &self.ram_megabytes)
            .finish()
    }
}

impl Clone for TaskRequestResources {
    fn clone(&self) -> Self {
        TaskRequestResources {
            cpu_cores: self.cpu_cores,
            gpu_devices: self.gpu_devices,
            ram_megabytes: self.ram_megabytes,
        }
    }
}

impl Copy for TaskRequestResources {}

impl PartialEq for TaskRequestResources {
    fn eq(&self, other: &Self) -> bool {
        self.cpu_cores == other.cpu_cores
            && self.gpu_devices == other.gpu_devices
            && self.ram_megabytes == other.ram_megabytes
    }
}

impl Eq for TaskRequestResources {}

impl std::hash::Hash for TaskRequestResources {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.cpu_cores.hash(state);
        self.gpu_devices.hash(state);
        self.ram_megabytes.hash(state);
    }
}

impl Default for TaskRequestResources {
    fn default() -> Self {
        TaskRequestResources {
            cpu_cores: CpuCoreCount::default(),
            gpu_devices: GpuDeviceCount::default(),
            ram_megabytes: RamMegabytes::default(),
        }
    }
}

/// A task being handed to a worker.
pub struct TaskAssignmentRequest {
    pub task_id: TaskId,
    pub payload: BytePayload,
    pub required_resources: TaskRequestResources,
    pub timeout: TimeoutMillis,
}

impl TaskAssignmentRequest {
    pub fn new(
        task_id: TaskId,
        payload: BytePayload,
        required_resources: TaskRequestResources,
        timeout: TimeoutMillis,
    ) -> TaskAssignmentRequest {
        TaskAssignmentRequest {
            task_id,
            payload,
            required_resources,
            timeout,
        }
    }
}

impl fmt::Debug for TaskAssignmentRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskAssignmentRequest")
            .field("task_id", &self.task_id)
            .field("payload", &self.payload)
            .field("required_resources", &self.required_resources)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl Clone for TaskAssignmentRequest {
    fn clone(&self) -> Self {
        TaskAssignmentRequest {
            task_id: self.task_id.clone(),
            payload: self.payload.clone(),
            required_resources: self.required_resources,
            timeout: self.timeout,
        }
    }
}

impl PartialEq for TaskAssignmentRequest {
    fn eq(&self, other: &Self) -> bool {
        self.task_id == other.task_id
            && self.payload == other.payload
            && self.required_resources == other.required_resources
            && self.timeout == other.timeout
    }
}

impl Eq for TaskAssignmentRequest {}

impl std::hash::Hash for TaskAssignmentRequest {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.task_id.hash(state);
        self.payload.hash(state);
        self.required_resources.hash(state);
        self.timeout.hash(state);
    }
}

impl Default for TaskAssignmentRequest {
    fn default() -> Self {
        TaskAssignmentRequest {
            task_id: TaskId::default(),
            payload: BytePayload::default(),
            required_resources: TaskRequestResources::default(),
            timeout: TimeoutMillis::default(),
        }
    }
}

/// What a worker reports back after running a task.
pub struct TaskResultReport {
    pub task_id: TaskId,
    pub status: TaskStatus,
    pub execution_time: ExecutionMillis,
    pub result: BytePayload,
}

impl TaskResultReport {
    pub fn new(
        task_id: TaskId,
        status: TaskStatus,
        execution_time: ExecutionMillis,
        result: BytePayload,
    ) -> TaskResultReport {
        TaskResultReport {
            task_id,
            status,
            execution_time,
            result,
        }
    }

    pub fn succeeded(task_id: TaskId, execution_time: ExecutionMillis, result: BytePayload) -> TaskResultReport {
        TaskResultReport {
            task_id,
            status: TaskStatus::Completed,
            execution_time,
            result,
        }
    }

    pub fn failed(task_id: TaskId, execution_time: ExecutionMillis, message: BytePayload) -> TaskResultReport {
        TaskResultReport {
            task_id,
            status: TaskStatus::Failed,
            execution_time,
            result: message,
        }
    }

    pub fn is_success(&self) -> bool {
        self.status == TaskStatus::Completed
    }
}

impl fmt::Debug for TaskResultReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskResultReport")
            .field("task_id", &self.task_id)
            .field("status", &self.status)
            .field("execution_time", &self.execution_time)
            .field("result", &self.result)
            .finish()
    }
}

impl Clone for TaskResultReport {
    fn clone(&self) -> Self {
        TaskResultReport {
            task_id: self.task_id.clone(),
            status: self.status,
            execution_time: self.execution_time,
            result: self.result.clone(),
        }
    }
}

impl PartialEq for TaskResultReport {
    fn eq(&self, other: &Self) -> bool {
        self.task_id == other.task_id
            && self.status == other.status
            && self.execution_time == other.execution_time
            && self.result == other.result
    }
}

impl Eq for TaskResultReport {}

impl std::hash::Hash for TaskResultReport {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.task_id.hash(state);
        self.status.hash(state);
        self.execution_time.hash(state);
        self.result.hash(state);
    }
}

impl Default for TaskResultReport {
    fn default() -> Self {
        TaskResultReport {
            task_id: TaskId::default(),
            status: TaskStatus::default(),
            execution_time: ExecutionMillis::default(),
            result: BytePayload::default(),
        }
    }
}

/// The `NodeDiscovery` payload: the announcing node's id, and nothing else.
pub struct NodeDiscoveryAnnouncement {
    pub node_id: NodeId,
}

impl NodeDiscoveryAnnouncement {
    pub fn new(node_id: NodeId) -> NodeDiscoveryAnnouncement {
        NodeDiscoveryAnnouncement { node_id }
    }
}

impl fmt::Debug for NodeDiscoveryAnnouncement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeDiscoveryAnnouncement({})", self.node_id)
    }
}

impl Clone for NodeDiscoveryAnnouncement {
    fn clone(&self) -> Self {
        NodeDiscoveryAnnouncement {
            node_id: self.node_id.clone(),
        }
    }
}

impl PartialEq for NodeDiscoveryAnnouncement {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
    }
}

impl Eq for NodeDiscoveryAnnouncement {}

impl std::hash::Hash for NodeDiscoveryAnnouncement {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
    }
}

impl Default for NodeDiscoveryAnnouncement {
    fn default() -> Self {
        NodeDiscoveryAnnouncement {
            node_id: NodeId::default(),
        }
    }
}

/// The coordinator's `NodeDiscoveryResponse` payload, a JSON document.
///
/// Zig built `{"nodes":N,"alive":N,"tasks":N,"timestamp":N}` with `allocPrint`.
/// The same key order is emitted here.
pub struct DiscoveryStateReport {
    pub node_count: NodeCount,
    pub alive_count: NodeCount,
    pub task_count: TaskCount,
    pub timestamp: TimestampMillis,
}

impl DiscoveryStateReport {
    pub fn new(
        node_count: NodeCount,
        alive_count: NodeCount,
        task_count: TaskCount,
        timestamp: TimestampMillis,
    ) -> DiscoveryStateReport {
        DiscoveryStateReport {
            node_count,
            alive_count,
            task_count,
            timestamp,
        }
    }

    pub fn to_json_value(&self) -> JsonValue {
        let mut object = JsonObject::empty();
        object.insert_integer("nodes", i64::from(self.node_count.as_u32()));
        object.insert_integer("alive", i64::from(self.alive_count.as_u32()));
        object.insert_integer("tasks", i64::from(self.task_count.as_u32()));
        object.insert_integer("timestamp", self.timestamp.as_i64());
        JsonValue::Object(object)
    }

    pub fn to_json_text(&self) -> String {
        JsonWriter::compact(&self.to_json_value())
    }

    pub fn from_json_text(text: &str) -> std::result::Result<DiscoveryStateReport, JsonParseError> {
        let value = JsonParser::parse(text)?;
        let object = match value.as_object() {
            Some(object) => object,
            None => return Err(JsonParseError::UnexpectedCharacter {
                offset: 0,
                found: 'x',
            }),
        };
        let read_integer = |key: &str| -> std::result::Result<i64, JsonParseError> {
            object
                .get(key)
                .and_then(|value| value.as_integer())
                .ok_or(JsonParseError::UnexpectedCharacter {
                    offset: 0,
                    found: 'x',
                })
        };
        Ok(DiscoveryStateReport {
            node_count: NodeCount::new(read_integer("nodes")? as u32),
            alive_count: NodeCount::new(read_integer("alive")? as u32),
            task_count: TaskCount::new(read_integer("tasks")? as u32),
            timestamp: TimestampMillis::new(read_integer("timestamp")?),
        })
    }
}

impl fmt::Debug for DiscoveryStateReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DiscoveryStateReport({})", self.to_json_text())
    }
}

impl Clone for DiscoveryStateReport {
    fn clone(&self) -> Self {
        DiscoveryStateReport {
            node_count: self.node_count,
            alive_count: self.alive_count,
            task_count: self.task_count,
            timestamp: self.timestamp,
        }
    }
}

impl Copy for DiscoveryStateReport {}

impl PartialEq for DiscoveryStateReport {
    fn eq(&self, other: &Self) -> bool {
        self.node_count == other.node_count
            && self.alive_count == other.alive_count
            && self.task_count == other.task_count
            && self.timestamp == other.timestamp
    }
}

impl Eq for DiscoveryStateReport {}

impl std::hash::Hash for DiscoveryStateReport {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_count.hash(state);
        self.alive_count.hash(state);
        self.task_count.hash(state);
        self.timestamp.hash(state);
    }
}

impl Default for DiscoveryStateReport {
    fn default() -> Self {
        DiscoveryStateReport {
            node_count: NodeCount::default(),
            alive_count: NodeCount::default(),
            task_count: TaskCount::default(),
            timestamp: TimestampMillis::default(),
        }
    }
}

/// The text of an admin command, as the console sends it.
pub struct AdminCommandRequest {
    pub command_text: ByteString,
}

impl AdminCommandRequest {
    pub fn new(command_text: ByteString) -> AdminCommandRequest {
        AdminCommandRequest { command_text }
    }

    pub fn from_text(text: &str) -> AdminCommandRequest {
        AdminCommandRequest {
            command_text: ByteString::from_text(text),
        }
    }

    pub fn as_str(&self) -> std::borrow::Cow<'_, str> {
        self.command_text.as_text()
    }

    pub fn to_payload(&self) -> BytePayload {
        BytePayload::new(self.command_text.bytes.clone())
    }
}

impl fmt::Debug for AdminCommandRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdminCommandRequest({})", self.command_text)
    }
}

impl Clone for AdminCommandRequest {
    fn clone(&self) -> Self {
        AdminCommandRequest {
            command_text: self.command_text.clone(),
        }
    }
}

impl PartialEq for AdminCommandRequest {
    fn eq(&self, other: &Self) -> bool {
        self.command_text == other.command_text
    }
}

impl Eq for AdminCommandRequest {}

impl std::hash::Hash for AdminCommandRequest {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.command_text.hash(state);
    }
}

impl Default for AdminCommandRequest {
    fn default() -> Self {
        AdminCommandRequest {
            command_text: ByteString::default(),
        }
    }
}

/// The coordinator's answer to an admin command: its raw text.
pub struct AdminCommandReply {
    pub response_text: ByteString,
}

impl AdminCommandReply {
    pub fn new(response_text: ByteString) -> AdminCommandReply {
        AdminCommandReply { response_text }
    }

    pub fn from_text(text: &str) -> AdminCommandReply {
        AdminCommandReply {
            response_text: ByteString::from_text(text),
        }
    }

    pub fn from_payload(payload: &BytePayload) -> AdminCommandReply {
        AdminCommandReply {
            response_text: ByteString::new(payload.as_slice().to_vec()),
        }
    }

    pub fn as_str(&self) -> std::borrow::Cow<'_, str> {
        self.response_text.as_text()
    }

    pub fn to_payload(&self) -> BytePayload {
        BytePayload::new(self.response_text.bytes.clone())
    }
}

impl fmt::Debug for AdminCommandReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdminCommandReply({})", self.response_text)
    }
}

impl Clone for AdminCommandReply {
    fn clone(&self) -> Self {
        AdminCommandReply {
            response_text: self.response_text.clone(),
        }
    }
}

impl PartialEq for AdminCommandReply {
    fn eq(&self, other: &Self) -> bool {
        self.response_text == other.response_text
    }
}

impl Eq for AdminCommandReply {}

impl std::hash::Hash for AdminCommandReply {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.response_text.hash(state);
    }
}

impl Default for AdminCommandReply {
    fn default() -> Self {
        AdminCommandReply {
            response_text: ByteString::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AdminCommandRequest;
    use super::DiscoveryStateReport;
    use super::HeartbeatAcknowledgement;
    use super::NodeDiscoveryAnnouncement;
    use super::TaskRequestResources;
    use dcn_base::ids::NodeId;
    use dcn_base::measures::CpuCoreCount;
    use dcn_base::measures::NodeCount;
    use dcn_base::measures::RamKilobytes;
    use dcn_base::measures::RamMegabytes;
    use dcn_base::measures::TaskCount;
    use dcn_base::measures::TimestampMillis;
    use dcn_model::requirements::TaskResourceRequirements;

    #[test]
    fn heartbeat_acknowledgement_text_matches_zig() {
        let acknowledgement = HeartbeatAcknowledgement::new(NodeId::from_text("worker-001"));
        assert_eq!(acknowledgement.to_text(), "ack:worker-001");
        assert_eq!(
            HeartbeatAcknowledgement::parse("ack:worker-001"),
            Some(acknowledgement)
        );
        assert_eq!(HeartbeatAcknowledgement::parse("nope"), None);
        assert_eq!(HeartbeatAcknowledgement::parse("ack:"), None);
    }

    #[test]
    fn discovery_state_json_matches_the_zig_key_order() {
        let report = DiscoveryStateReport::new(
            NodeCount::new(3),
            NodeCount::new(2),
            TaskCount::new(7),
            TimestampMillis::new(4321),
        );
        assert_eq!(
            report.to_json_text(),
            r#"{"nodes":3,"alive":2,"tasks":7,"timestamp":4321}"#
        );
        assert_eq!(
            DiscoveryStateReport::from_json_text(report.to_json_text().as_str()).unwrap(),
            report
        );
        assert!(DiscoveryStateReport::from_json_text("{\"nodes\":1}").is_err());
    }

    #[test]
    fn task_requirements_convert_between_kilobytes_and_the_wire_unit() {
        let requirements =
            TaskResourceRequirements::new(CpuCoreCount::new(2), Default::default(), RamKilobytes::new(512 * 1024));
        let wire = TaskRequestResources::from_requirements(&requirements);
        assert_eq!(wire.ram_megabytes, RamMegabytes::new(512));
        assert_eq!(wire.to_requirements(), requirements);
    }

    #[test]
    fn discovery_announcement_carries_only_the_node_id() {
        let announcement = NodeDiscoveryAnnouncement::new(NodeId::from_text("worker-9"));
        assert_eq!(announcement.node_id.as_text(), "worker-9");
    }

    #[test]
    fn admin_request_exposes_its_text() {
        let request = AdminCommandRequest::from_text("list-nodes");
        assert_eq!(request.as_str(), "list-nodes");
        assert_eq!(request.to_payload().as_slice(), b"list-nodes");
    }
}
