//! The v1 encoder and decoder, field for field as `serialization.zig` wrote
//! them.
//!
//! Two encoding rules keep the bytes identical to the Zig implementation:
//!
//! * `f64` fields are written as their IEEE-754 bit pattern (`@bitCast`).
//! * The megabyte/gigabyte views of an integer measure are computed with the
//!   same expression Zig used, e.g. `total_ram_kb / (1024.0 * 1024.0)` and
//!   `total_ram_gb * contribution_fraction`, rather than by scaling the
//!   integer first. That is why `NodeResources` keeps the pair
//!   (`total_ram`, `contribution`) and not a pre-scaled float.

use dcn_base::bytes::BytePayload;
use dcn_base::constants::MAX_MESSAGE_SIZE;
use dcn_base::ids::MAX_NODE_ID_LEN;
use dcn_base::ids::MAX_SENDER_ID_LEN;
use dcn_base::ids::MAX_TASK_ID_LEN;
use dcn_base::ids::NodeId;
use dcn_base::ids::SenderId;
use dcn_base::ids::TaskId;
use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::ExecutionMillis;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::PriorityLevel;
use dcn_base::measures::RamMegabytes;
use dcn_base::measures::RamKilobytes;
use dcn_base::measures::TimeoutMillis;
use dcn_base::measures::TimestampMillis;
use dcn_base::measures::UtilizationBasisPoints;
use dcn_base::message_type::MessageType;
use dcn_base::task_status::TaskStatus;
use dcn_codec::binary::BigEndianReader;
use dcn_codec::binary::BigEndianWriter;
use dcn_model::metrics::SystemMetrics;
use dcn_model::resources::NodeResources;

use crate::error::ProtocolError;
use crate::messages::AdminCommandReply;
use crate::messages::AdminCommandRequest;
use crate::messages::DiscoveryStateReport;
use crate::messages::HeartbeatAcknowledgement;
use crate::messages::HeartbeatReport;
use crate::messages::MessageEnvelope;
use crate::messages::NodeDiscoveryAnnouncement;
use crate::messages::TaskAssignmentRequest;
use crate::messages::TaskRequestResources;
use crate::messages::TaskResultReport;

/// Shortest heartbeat payload the Zig decoder accepted (`data.len < 50` was
/// rejected before any field was read).
pub const MIN_HEARTBEAT_PAYLOAD_LENGTH: usize = 50;

/// Encodes and decodes v1 messages.
pub struct MessageCodec;

impl MessageCodec {
    /// `encodeMessage`: type byte, sender id, timestamp, payload.
    pub fn encode_envelope(envelope: &MessageEnvelope) -> BytePayload {
        let mut writer = BigEndianWriter::with_capacity(
            MAX_SENDER_ID_LEN.min(envelope.sender_id.as_bytes().len()) + 17,
        );
        writer.write_u8(envelope.message_type.to_wire_u8());
        writer.write_length_prefixed_bytes(envelope.sender_id.as_bytes());
        writer.write_i64(envelope.timestamp.as_i64());
        writer.write_length_prefixed_bytes(envelope.payload.as_slice());
        BytePayload::new(writer.into_buffer())
    }

    /// `decodeMessage`.
    pub fn decode_envelope(payload: &BytePayload) -> std::result::Result<MessageEnvelope, ProtocolError> {
        let mut reader = BigEndianReader::new(payload.as_slice());
        let type_byte = reader.read_u8()?;
        let message_type = MessageType::from_wire_u8(type_byte)
            .ok_or(ProtocolError::UnknownMessageType { byte: type_byte })?;

        let sender_bytes = reader.read_length_prefixed_bytes(MAX_SENDER_ID_LEN)?;
        let sender_id = SenderId::new(sender_bytes.to_vec());

        let timestamp = TimestampMillis::new(reader.read_i64()?);
        let payload_bytes = reader.read_length_prefixed_bytes(MAX_MESSAGE_SIZE)?;

        Ok(MessageEnvelope::new(
            message_type,
            sender_id,
            timestamp,
            BytePayload::from_slice(payload_bytes),
        ))
    }

    /// `encodeHeartbeat`.
    ///
    /// `total_ram_gb` is written as `total_ram_kb / (1024 * 1024)` and
    /// `available_ram_gb` as `total_ram_gb * contribution`, both in `f64`,
    /// exactly as the Zig writer computed them.
    pub fn encode_heartbeat(report: &HeartbeatReport) -> BytePayload {
        let total_ram_gb = report.resources.total_ram.as_gigabytes_f64();
        let contribution = report.resources.contribution.as_fraction_f64();
        let available_ram_gb = total_ram_gb * contribution;

        let mut writer = BigEndianWriter::with_capacity(128);
        writer.write_length_prefixed_bytes(report.node_id.as_bytes());
        writer.write_u32(report.resources.total_cpu_cores.as_u32());
        writer.write_u32(report.resources.total_gpu_devices.as_u32());
        writer.write_f64(total_ram_gb);
        writer.write_u32(report.resources.available_cpu_cores.as_u32());
        writer.write_u32(report.resources.available_gpu_devices.as_u32());
        writer.write_f64(available_ram_gb);
        writer.write_f64(contribution);
        writer.write_u8(report.resources.priority.as_u8());

        writer.write_i64(report.metrics.timestamp.as_i64());
        writer.write_f64(report.metrics.cpu_utilization.as_percent_f64());
        writer.write_f64(report.metrics.gpu_utilization.as_percent_f64());
        writer.write_f64(report.metrics.ram_usage.as_megabytes_f64());
        BytePayload::new(writer.into_buffer())
    }

    /// `decodeHeartbeat`.
    pub fn decode_heartbeat(
        payload: &BytePayload,
    ) -> std::result::Result<HeartbeatReport, ProtocolError> {
        if payload.len() < MIN_HEARTBEAT_PAYLOAD_LENGTH {
            return Err(ProtocolError::Malformed {
                detail: format!(
                    "heartbeat payload of {} bytes is shorter than the {} byte minimum",
                    payload.len(),
                    MIN_HEARTBEAT_PAYLOAD_LENGTH
                ),
            });
        }
        let mut reader = BigEndianReader::new(payload.as_slice());
        let node_bytes = reader.read_length_prefixed_bytes(MAX_NODE_ID_LEN)?;
        let node_id = NodeId::from_bytes(node_bytes.to_vec()).map_err(|error| {
            ProtocolError::InvalidIdentifier {
                detail: error.message(),
            }
        })?;

        let total_cpu_cores = CpuCoreCount::new(reader.read_u32()?);
        let total_gpu_devices = GpuDeviceCount::new(reader.read_u32()?);
        let total_ram = RamKilobytes::from_gigabytes_f64(reader.read_f64()?);
        let available_cpu_cores = CpuCoreCount::new(reader.read_u32()?);
        let available_gpu_devices = GpuDeviceCount::new(reader.read_u32()?);
        let available_ram = RamKilobytes::from_gigabytes_f64(reader.read_f64()?);
        let contribution =
            dcn_base::measures::ContributionBasisPoints::from_fraction_f64(reader.read_f64()?);
        let priority = PriorityLevel::new(reader.read_u8()?);

        let timestamp = TimestampMillis::new(reader.read_i64()?);
        let cpu_utilization = UtilizationBasisPoints::from_percent_f64(reader.read_f64()?);
        let gpu_utilization = UtilizationBasisPoints::from_percent_f64(reader.read_f64()?);
        let ram_usage = RamKilobytes::from_megabytes_f64(reader.read_f64()?);

        let resources = NodeResources {
            node_id: node_id.clone(),
            total_cpu_cores,
            total_gpu_devices,
            total_ram,
            available_cpu_cores,
            available_gpu_devices,
            available_ram,
            contribution,
            priority,
        };

        let mut metrics = SystemMetrics::zeroed(node_id.clone());
        metrics.cpu_utilization = cpu_utilization;
        metrics.gpu_utilization = gpu_utilization;
        metrics.ram_usage = ram_usage;
        metrics.timestamp = timestamp;

        Ok(HeartbeatReport::new(node_id, resources, metrics))
    }

    /// `encodeTask`: the task assignment payload.
    pub fn encode_task_assignment(request: &TaskAssignmentRequest) -> BytePayload {
        let mut writer = BigEndianWriter::with_capacity(request.payload.len() + 32);
        writer.write_length_prefixed_bytes(request.task_id.as_bytes());
        writer.write_length_prefixed_bytes(request.payload.as_slice());
        writer.write_u32(request.required_resources.cpu_cores.as_u32());
        writer.write_u32(request.required_resources.gpu_devices.as_u32());
        writer.write_u32(request.required_resources.ram_megabytes.as_u32());
        writer.write_u64(request.timeout.as_u64());
        BytePayload::new(writer.into_buffer())
    }

    /// `decodeTask`.
    pub fn decode_task_assignment(
        payload: &BytePayload,
    ) -> std::result::Result<TaskAssignmentRequest, ProtocolError> {
        let mut reader = BigEndianReader::new(payload.as_slice());
        let task_bytes = reader.read_length_prefixed_bytes(MAX_TASK_ID_LEN)?;
        let task_id =
            TaskId::from_bytes(task_bytes.to_vec()).map_err(|error| ProtocolError::InvalidIdentifier {
                detail: error.message(),
            })?;
        let task_payload = reader.read_length_prefixed_bytes(MAX_MESSAGE_SIZE)?.to_vec();
        let cpu_cores = CpuCoreCount::new(reader.read_u32()?);
        let gpu_devices = GpuDeviceCount::new(reader.read_u32()?);
        let ram_megabytes = RamMegabytes::new(reader.read_u32()?);
        let timeout = TimeoutMillis::new(reader.read_u64()?);

        Ok(TaskAssignmentRequest::new(
            task_id,
            BytePayload::new(task_payload),
            TaskRequestResources::new(cpu_cores, gpu_devices, ram_megabytes),
            timeout,
        ))
    }

    /// `encodeTaskResult`.
    pub fn encode_task_result(report: &TaskResultReport) -> BytePayload {
        let mut writer = BigEndianWriter::with_capacity(report.result.len() + 24);
        writer.write_length_prefixed_bytes(report.task_id.as_bytes());
        writer.write_u8(report.status.to_wire_u8());
        writer.write_u64(report.execution_time.as_u64());
        writer.write_length_prefixed_bytes(report.result.as_slice());
        BytePayload::new(writer.into_buffer())
    }

    /// `decodeTaskResult`.
    pub fn decode_task_result(
        payload: &BytePayload,
    ) -> std::result::Result<TaskResultReport, ProtocolError> {
        let mut reader = BigEndianReader::new(payload.as_slice());
        let task_bytes = reader.read_length_prefixed_bytes(MAX_TASK_ID_LEN)?;
        let task_id =
            TaskId::from_bytes(task_bytes.to_vec()).map_err(|error| ProtocolError::InvalidIdentifier {
                detail: error.message(),
            })?;
        let status_byte = reader.read_u8()?;
        let status = TaskStatus::from_wire_u8(status_byte)
            .ok_or(ProtocolError::UnknownTaskStatus { byte: status_byte })?;
        let execution_time = ExecutionMillis::new(reader.read_u64()?);
        let result = reader.read_length_prefixed_bytes(MAX_MESSAGE_SIZE)?.to_vec();
        Ok(TaskResultReport::new(
            task_id,
            status,
            execution_time,
            BytePayload::new(result),
        ))
    }

    /// The heartbeat acknowledgement payload, which is plain text.
    pub fn encode_heartbeat_acknowledgement(
        acknowledgement: &HeartbeatAcknowledgement,
    ) -> BytePayload {
        BytePayload::from_slice(acknowledgement.to_text().as_bytes())
    }

    pub fn decode_heartbeat_acknowledgement(
        payload: &BytePayload,
    ) -> std::result::Result<HeartbeatAcknowledgement, ProtocolError> {
        let text = String::from_utf8_lossy(payload.as_slice()).into_owned();
        HeartbeatAcknowledgement::parse(text.as_str())
            .ok_or(ProtocolError::InvalidAcknowledgement { text })
    }

    /// The `NodeDiscovery` payload: the node id as raw bytes.
    pub fn encode_node_discovery(announcement: &NodeDiscoveryAnnouncement) -> BytePayload {
        BytePayload::from_slice(announcement.node_id.as_bytes())
    }

    pub fn decode_node_discovery(
        payload: &BytePayload,
    ) -> std::result::Result<NodeDiscoveryAnnouncement, ProtocolError> {
        let node_id = NodeId::from_bytes(payload.as_slice().to_vec()).map_err(|error| {
            ProtocolError::InvalidIdentifier {
                detail: error.message(),
            }
        })?;
        Ok(NodeDiscoveryAnnouncement::new(node_id))
    }

    pub fn encode_discovery_state(report: &DiscoveryStateReport) -> BytePayload {
        BytePayload::from_slice(report.to_json_text().as_bytes())
    }

    pub fn decode_discovery_state(
        payload: &BytePayload,
    ) -> std::result::Result<DiscoveryStateReport, ProtocolError> {
        let text = String::from_utf8_lossy(payload.as_slice()).into_owned();
        DiscoveryStateReport::from_json_text(text.as_str()).map_err(|error| {
            ProtocolError::InvalidDiscoveryState {
                detail: error.message(),
            }
        })
    }

    /// The admin command travels as its raw text, exactly as Zig sent it.
    pub fn encode_admin_request(request: &AdminCommandRequest) -> BytePayload {
        request.to_payload()
    }

    pub fn decode_admin_request(
        payload: &BytePayload,
    ) -> std::result::Result<AdminCommandRequest, ProtocolError> {
        if payload.is_empty() {
            return Err(ProtocolError::Malformed {
                detail: String::from("empty admin command payload"),
            });
        }
        Ok(AdminCommandRequest::new(dcn_base::bytes::ByteString::new(
            payload.as_slice().to_vec(),
        )))
    }

    pub fn encode_admin_reply(reply: &AdminCommandReply) -> BytePayload {
        reply.to_payload()
    }

    pub fn decode_admin_reply(
        payload: &BytePayload,
    ) -> std::result::Result<AdminCommandReply, ProtocolError> {
        Ok(AdminCommandReply::from_payload(payload))
    }
}

#[cfg(test)]
mod tests {
    use super::MessageCodec;
    use crate::messages::AdminCommandReply;
    use crate::messages::AdminCommandRequest;
    use crate::messages::DiscoveryStateReport;
    use crate::messages::HeartbeatAcknowledgement;
    use crate::messages::HeartbeatReport;
    use crate::messages::MessageEnvelope;
    use crate::messages::NodeDiscoveryAnnouncement;
    use crate::messages::TaskAssignmentRequest;
    use crate::messages::TaskRequestResources;
    use crate::messages::TaskResultReport;
    use dcn_base::bytes::BytePayload;
    use dcn_base::ids::NodeId;
    use dcn_base::ids::SenderId;
    use dcn_base::ids::TaskId;
    use dcn_base::measures::ContributionBasisPoints;
    use dcn_base::measures::CpuCoreCount;
    use dcn_base::measures::ExecutionMillis;
    use dcn_base::measures::GpuDeviceCount;
    use dcn_base::measures::NodeCount;
    use dcn_base::measures::PriorityLevel;
    use dcn_base::measures::RamKilobytes;
    use dcn_base::measures::RamMegabytes;
    use dcn_base::measures::TaskCount;
    use dcn_base::measures::TimeoutMillis;
    use dcn_base::measures::TimestampMillis;
    use dcn_base::measures::UtilizationBasisPoints;
    use dcn_base::message_type::MessageType;
    use dcn_base::task_status::TaskStatus;
    use dcn_model::metrics::SystemMetrics;
    use dcn_model::resources::NodeResources;

    /// The heartbeat golden vector: node `n1`, 8 cores, 0 GPUs, 32 GiB total,
    /// 80 % contribution, priority 5, timestamp 1000, 45.5 % CPU, 0 % GPU,
    /// 2048 MB used.
    const GOLDEN_HEARTBEAT: &[u8] = &[
        0x00, 0x00, 0x00, 0x02, 0x6E, 0x31, 0x00, 0x00,
        0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x40, 0x40,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x40, 0x39,
        0x99, 0x99, 0x99, 0x99, 0x99, 0x9A, 0x3F, 0xE9,
        0x99, 0x99, 0x99, 0x99, 0x99, 0x9A, 0x05, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xE8, 0x40,
        0x46, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
        0xA0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    /// The envelope carrying `GOLDEN_HEARTBEAT`: type 1, sender `w1`,
    /// timestamp 1.
    const GOLDEN_ENVELOPE_PREFIX: &[u8] = &[
        0x01, 0x00, 0x00, 0x00, 0x02, 0x77, 0x31, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
        0x00, 0x00, 0x4F,
    ];

    fn sample_heartbeat() -> HeartbeatReport {
        let resources = NodeResources::advertised(
            NodeId::from_text("n1"),
            CpuCoreCount::new(8),
            GpuDeviceCount::ZERO,
            RamKilobytes::new(32 * 1024 * 1024),
            ContributionBasisPoints::EIGHTY_PERCENT,
            PriorityLevel::NORMAL,
        );
        let mut metrics = SystemMetrics::zeroed(NodeId::from_text("n1"));
        metrics.cpu_utilization = UtilizationBasisPoints::from_percent_f64(45.5);
        metrics.gpu_utilization = UtilizationBasisPoints::ZERO;
        metrics.ram_usage = RamKilobytes::new(2048 * 1024);
        metrics.timestamp = TimestampMillis::new(1000);
        HeartbeatReport::new(NodeId::from_text("n1"), resources, metrics)
    }

    #[test]
    fn heartbeat_encoding_matches_the_transcribed_golden_bytes() {
        let encoded = MessageCodec::encode_heartbeat(&sample_heartbeat());
        assert_eq!(encoded.len(), GOLDEN_HEARTBEAT.len());
        assert_eq!(encoded.as_slice(), GOLDEN_HEARTBEAT);
    }

    #[test]
    fn heartbeat_round_trips_through_the_decoder() {
        let encoded = MessageCodec::encode_heartbeat(&sample_heartbeat());
        let decoded = MessageCodec::decode_heartbeat(&encoded).unwrap();
        assert_eq!(decoded, sample_heartbeat());
    }

    #[test]
    fn short_heartbeat_payloads_are_rejected_like_zig_did() {
        let short = BytePayload::from_slice(&[0u8; 49]);
        let outcome = MessageCodec::decode_heartbeat(&short);
        assert!(matches!(outcome, Err(crate::error::ProtocolError::Malformed { .. })));
    }

    #[test]
    fn envelope_encoding_matches_the_golden_prefix() {
        let heartbeat = MessageCodec::encode_heartbeat(&sample_heartbeat());
        let envelope = MessageEnvelope::new(
            MessageType::Heartbeat,
            SenderId::from_text("w1"),
            TimestampMillis::new(1),
            heartbeat.clone(),
        );
        let encoded = MessageCodec::encode_envelope(&envelope);
        assert_eq!(&encoded.as_slice()[..GOLDEN_ENVELOPE_PREFIX.len()], GOLDEN_ENVELOPE_PREFIX);
        assert_eq!(encoded.len(), GOLDEN_ENVELOPE_PREFIX.len() + heartbeat.len() + 0);
        assert_eq!(MessageCodec::decode_envelope(&encoded).unwrap(), envelope);
    }

    #[test]
    fn task_assignment_encoding_matches_the_golden_bytes() {
        let request = TaskAssignmentRequest::new(
            TaskId::from_text("t1"),
            BytePayload::from_slice(b"abcd"),
            TaskRequestResources::new(
                CpuCoreCount::new(2),
                GpuDeviceCount::new(1),
                RamMegabytes::new(512),
            ),
            TimeoutMillis::new(5000),
        );
        let expected: &[u8] = &[
            0x00, 0x00, 0x00, 0x02, 0x74, 0x31, 0x00, 0x00,
            0x00, 0x04, 0x61, 0x62, 0x63, 0x64, 0x00, 0x00,
            0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00,
            0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x13, 0x88,
        ];
        let encoded = MessageCodec::encode_task_assignment(&request);
        assert_eq!(encoded.as_slice(), expected);
        assert_eq!(MessageCodec::decode_task_assignment(&encoded).unwrap(), request);
    }

    #[test]
    fn task_result_encoding_matches_the_golden_bytes() {
        let report = TaskResultReport::succeeded(
            TaskId::from_text("t1"),
            ExecutionMillis::new(1234),
            BytePayload::from_slice(b"ok"),
        );
        let expected: &[u8] = &[
            0x00, 0x00, 0x00, 0x02, 0x74, 0x31, 0x05, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0xD2, 0x00,
            0x00, 0x00, 0x02, 0x6F, 0x6B,
        ];
        let encoded = MessageCodec::encode_task_result(&report);
        assert_eq!(encoded.as_slice(), expected);
        assert_eq!(MessageCodec::decode_task_result(&encoded).unwrap(), report);
    }

    #[test]
    fn task_result_status_bytes_are_mapped_both_ways() {
        let failed = TaskResultReport::failed(
            TaskId::from_text("t2"),
            ExecutionMillis::new(9),
            BytePayload::from_slice(b"boom"),
        );
        let encoded = MessageCodec::encode_task_result(&failed);
        assert_eq!(encoded.as_slice()[6], TaskStatus::Failed.to_wire_u8());
        let decoded = MessageCodec::decode_task_result(&encoded).unwrap();
        assert_eq!(decoded.status, TaskStatus::Failed);
        assert!(!decoded.is_success());
    }

    #[test]
    fn unknown_message_types_and_statuses_are_rejected() {
        let mut bytes = vec![0x09u8];
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        bytes.extend_from_slice(&[0u8; 8]);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        let outcome = MessageCodec::decode_envelope(&BytePayload::new(bytes));
        assert_eq!(
            outcome.unwrap_err(),
            crate::error::ProtocolError::UnknownMessageType { byte: 9 }
        );

        let mut result_bytes = vec![0, 0, 0, 2, b't', b'1'];
        result_bytes.push(99);
        result_bytes.extend_from_slice(&[0u8; 8]);
        result_bytes.extend_from_slice(&[0, 0, 0, 0]);
        let outcome = MessageCodec::decode_task_result(&BytePayload::new(result_bytes));
        assert_eq!(
            outcome.unwrap_err(),
            crate::error::ProtocolError::UnknownTaskStatus { byte: 99 }
        );
    }

    #[test]
    fn acknowledgement_discovery_and_admin_payloads_round_trip() {
        let acknowledgement = HeartbeatAcknowledgement::new(NodeId::from_text("worker-001"));
        let encoded = MessageCodec::encode_heartbeat_acknowledgement(&acknowledgement);
        assert_eq!(encoded.as_slice(), b"ack:worker-001");
        assert_eq!(
            MessageCodec::decode_heartbeat_acknowledgement(&encoded).unwrap(),
            acknowledgement
        );

        let announcement = NodeDiscoveryAnnouncement::new(NodeId::from_text("worker-002"));
        let encoded = MessageCodec::encode_node_discovery(&announcement);
        assert_eq!(encoded.as_slice(), b"worker-002");
        assert_eq!(
            MessageCodec::decode_node_discovery(&encoded).unwrap(),
            announcement
        );

        let state = DiscoveryStateReport::new(
            NodeCount::new(2),
            NodeCount::new(1),
            TaskCount::new(5),
            TimestampMillis::new(77),
        );
        let encoded = MessageCodec::encode_discovery_state(&state);
        assert_eq!(
            encoded.as_slice(),
            br#"{"nodes":2,"alive":1,"tasks":5,"timestamp":77}"#
        );
        assert_eq!(MessageCodec::decode_discovery_state(&encoded).unwrap(), state);

        let request = AdminCommandRequest::from_text("list-nodes");
        let encoded = MessageCodec::encode_admin_request(&request);
        assert_eq!(encoded.as_slice(), b"list-nodes");
        assert_eq!(MessageCodec::decode_admin_request(&encoded).unwrap(), request);

        let reply = AdminCommandReply::from_text("{\"nodes\":[]}");
        let encoded = MessageCodec::encode_admin_reply(&reply);
        assert_eq!(
            MessageCodec::decode_admin_reply(&encoded).unwrap().as_str(),
            "{\"nodes\":[]}"
        );
    }

    #[test]
    fn oversized_sender_ids_are_refused() {
        let mut writer = dcn_codec::binary::BigEndianWriter::new();
        writer.write_u8(MessageType::Heartbeat.to_wire_u8());
        writer.write_u32(5000);
        writer.write_raw_bytes(&[0u8; 8]);
        let outcome = MessageCodec::decode_envelope(&BytePayload::new(writer.into_buffer()));
        assert!(outcome.is_err());
    }
}
