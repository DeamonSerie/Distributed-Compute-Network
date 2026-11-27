//! The on-disk record shapes.

use std::fmt;

use dcn_base::bytes::BytePayload;
use dcn_base::ids::NodeId;
use dcn_base::ids::TaskId;
use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::ExecutionMillis;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::PriorityLevel;
use dcn_base::measures::RamKilobytes;
use dcn_base::measures::RamMegabytes;
use dcn_base::measures::TimeoutMillis;
use dcn_base::measures::TimestampMillis;
use dcn_base::task_status::TaskStatus;
use dcn_codec::json::JsonValue;
use dcn_codec::json::JsonWriter;
use dcn_model::task::AssignmentState;
use dcn_model::task::ComputeTask;
use dcn_model::task::ExecutionWindow;
use dcn_model::task::TargetSelection;
use dcn_model::task::TaskOutcome;

/// A task as it lives on disk. The payload and target selection are persisted
/// so a restarted coordinator can resume the task unchanged.
pub struct PersistedTask {
    pub task_id: TaskId,
    pub required_cpu_cores: CpuCoreCount,
    pub required_gpu_devices: GpuDeviceCount,
    pub required_ram: RamKilobytes,
    pub timeout: TimeoutMillis,
    pub priority: PriorityLevel,
    pub status: TaskStatus,
    pub created_at: TimestampMillis,
    pub assignment: AssignmentState,
    pub execution: ExecutionWindow,
    pub outcome: TaskOutcome,
    pub payload_length: dcn_base::measures::ByteLength,
    pub payload: BytePayload,
    pub target_nodes: TargetSelection,
}

impl PersistedTask {
    pub fn from_task(task: &ComputeTask) -> PersistedTask {
        PersistedTask {
            task_id: task.id.clone(),
            required_cpu_cores: task.required_cpu_cores,
            required_gpu_devices: task.required_gpu_devices,
            required_ram: task.required_ram,
            timeout: task.timeout,
            priority: task.priority,
            status: task.status,
            created_at: task.created_at,
            assignment: task.assignment.clone(),
            execution: task.execution,
            outcome: task.outcome.clone(),
            payload_length: dcn_base::measures::ByteLength::from_usize(task.payload.len()),
            payload: task.payload.clone(),
            target_nodes: task.target_nodes.clone(),
        }
    }

    pub fn to_task(&self) -> ComputeTask {
        let mut task = ComputeTask::default();
        task.id = self.task_id.clone();
        task.payload = self.payload.clone();
        task.required_cpu_cores = self.required_cpu_cores;
        task.required_gpu_devices = self.required_gpu_devices;
        task.required_ram = self.required_ram;
        task.timeout = self.timeout;
        task.priority = self.priority;
        task.target_nodes = self.target_nodes.clone();
        task.created_at = self.created_at;
        task.assignment = self.assignment.clone();
        task.execution = self.execution;
        task.status = self.status;
        task.outcome = self.outcome.clone();
        task
    }

    pub fn to_json_value(&self) -> JsonValue {
        let mut object = dcn_codec::json::JsonObject::empty();
        object.insert_text("id", self.task_id.as_text().as_str());
        object.insert_integer("required_cpu_cores", i64::from(self.required_cpu_cores.as_u32()));
        object.insert_integer("required_gpu_devices", i64::from(self.required_gpu_devices.as_u32()));
        object.insert_integer("required_ram_mb", self.required_ram.as_megabytes_f64() as i64);
        object.insert_integer("timeout_ms", self.timeout.as_u64() as i64);
        object.insert_integer("priority", i64::from(self.priority.as_u8()));
        object.insert_integer("status", i64::from(self.status.to_wire_u8()));
        object.insert_integer("created_at", self.created_at.as_i64());
        object.insert_text("assigned_to", self.assignment.node_id_or_default().as_text().as_str());
        object.insert_integer("started_at", self.execution.started_at().map(|v| v.as_i64()).unwrap_or(0));
        object.insert_integer("completed_at", self.execution.completed_at().map(|v| v.as_i64()).unwrap_or(0));
        object.insert_integer("payload_len", self.payload_length.value as i64);
        object.insert_text("payload_hex", encode_hex(self.payload.as_slice()).as_str());
        object.insert_text("targets", join_target_nodes(&self.target_nodes).as_str());
        // Extra fields for faithful round-trips of the enum state.
        object.insert_integer("execution_time_ms", self.outcome.execution_time().as_u64() as i64);
        JsonValue::Object(object)
    }

    pub fn from_json_value(value: &JsonValue) -> std::result::Result<PersistedTask, crate::error::PersistenceError> {
        use crate::error::PersistenceError;
        let object = value.as_object().ok_or(PersistenceError::WrongFieldType {
            field: String::from("<document>"),
            expected: String::from("a JSON object"),
        })?;
        let get = |key: &str| -> std::result::Result<&JsonValue, PersistenceError> {
            object.get(key).ok_or(PersistenceError::MissingField {
                field: key.to_string(),
            })
        };
        let as_i64 = |key: &str| -> std::result::Result<i64, PersistenceError> {
            get(key)?.as_integer().ok_or(PersistenceError::WrongFieldType {
                field: key.to_string(),
                expected: String::from("an integer"),
            })
        };
        let as_text = |key: &str| -> std::result::Result<String, PersistenceError> {
            Ok(get(key)?.as_text().ok_or(PersistenceError::WrongFieldType {
                field: key.to_string(),
                expected: String::from("a string"),
            })?.as_text().into_owned())
        };

        let task_id = TaskId::parse(as_text("id")?.as_str()).map_err(|error| PersistenceError::OutOfRange {
            field: String::from("id"),
            detail: error.message(),
        })?;
        let required_cpu_cores = CpuCoreCount::new(as_i64("required_cpu_cores")? as u32);
        let required_gpu_devices = GpuDeviceCount::new(as_i64("required_gpu_devices")? as u32);
        let required_ram_mb = as_i64("required_ram_mb")? as u32;
        let required_ram = RamMegabytes::new(required_ram_mb).to_kilobytes();
        let timeout = TimeoutMillis::new(as_i64("timeout_ms")? as u64);
        let priority = PriorityLevel::new(as_i64("priority")? as u8);
        let status_byte = as_i64("status")? as u8;
        let status = TaskStatus::from_wire_u8(status_byte).ok_or(PersistenceError::OutOfRange {
            field: String::from("status"),
            detail: format!("unknown status byte {}", status_byte),
        })?;
        let created_at = TimestampMillis::new(as_i64("created_at")?);
        let assigned_text = as_text("assigned_to")?;
        let assignment = if assigned_text.is_empty() {
            AssignmentState::Unassigned
        } else {
            AssignmentState::AssignedTo(NodeId::parse(assigned_text.as_str()).map_err(|error| {
                PersistenceError::OutOfRange {
                    field: String::from("assigned_to"),
                    detail: error.message(),
                }
            })?)
        };
        let started_at = as_i64("started_at")?;
        let completed_at = as_i64("completed_at")?;
        let execution = if completed_at != 0 {
            ExecutionWindow::FinishedAt(TimestampMillis::new(completed_at))
        } else if started_at != 0 {
            ExecutionWindow::RunningSince(TimestampMillis::new(started_at))
        } else {
            ExecutionWindow::NotStarted
        };
        let payload_length = dcn_base::measures::ByteLength::from_usize(as_i64("payload_len")? as usize);
        let payload_hex = as_text("payload_hex").unwrap_or_default();
        let payload = decode_hex(payload_hex.as_str())
            .map(BytePayload::new)
            .unwrap_or_else(BytePayload::empty);
        let targets_text = as_text("targets").unwrap_or_default();
        let target_nodes = parse_target_nodes(targets_text.as_str());
        let execution_time = as_i64("execution_time_ms").unwrap_or(0) as u64;
        let outcome = match status {
            TaskStatus::Completed => TaskOutcome::Succeeded {
                result: BytePayload::empty(),
                execution_time: ExecutionMillis::new(execution_time),
            },
            TaskStatus::Failed => TaskOutcome::Failed {
                message: BytePayload::empty(),
                execution_time: ExecutionMillis::new(execution_time),
            },
            TaskStatus::TimedOut => TaskOutcome::TimedOut,
            TaskStatus::Cancelled => TaskOutcome::Cancelled,
            _ => TaskOutcome::Pending,
        };

        Ok(PersistedTask {
            task_id,
            required_cpu_cores,
            required_gpu_devices,
            required_ram,
            timeout,
            priority,
            status,
            created_at,
            assignment,
            execution,
            outcome,
            payload_length,
            payload,
            target_nodes,
        })
    }

    pub fn to_json_text(&self) -> String {
        JsonWriter::compact(&self.to_json_value())
    }

    pub fn from_json_text(text: &str) -> std::result::Result<PersistedTask, crate::error::PersistenceError> {
        let value = dcn_codec::json::JsonParser::parse(text)?;
        PersistedTask::from_json_value(&value)
    }
}

/// A snapshot of the whole cluster, as persisted.
pub struct PersistedNetworkState {
    pub node_count: u32,
    pub task_count: u32,
    pub timestamp: TimestampMillis,
    pub version: String,
}

impl PersistedNetworkState {
    pub fn new(node_count: u32, task_count: u32, timestamp: TimestampMillis) -> PersistedNetworkState {
        PersistedNetworkState {
            node_count,
            task_count,
            timestamp,
            version: String::from("1.0"),
        }
    }

    pub fn to_json_value(&self) -> JsonValue {
        let mut object = dcn_codec::json::JsonObject::empty();
        object.insert_integer("node_count", i64::from(self.node_count));
        object.insert_integer("task_count", i64::from(self.task_count));
        object.insert_integer("timestamp", self.timestamp.as_i64());
        object.insert_text("version", self.version.as_str());
        JsonValue::Object(object)
    }

    pub fn from_json_value(value: &JsonValue) -> std::result::Result<PersistedNetworkState, crate::error::PersistenceError> {
        use crate::error::PersistenceError;
        let object = value.as_object().ok_or(PersistenceError::WrongFieldType {
            field: String::from("<document>"),
            expected: String::from("a JSON object"),
        })?;
        let get_i64 = |key: &str| -> std::result::Result<i64, PersistenceError> {
            object
                .get(key)
                .and_then(|v| v.as_integer())
                .ok_or(PersistenceError::MissingField {
                    field: key.to_string(),
                })
        };
        Ok(PersistedNetworkState {
            node_count: get_i64("node_count")? as u32,
            task_count: get_i64("task_count")? as u32,
            timestamp: TimestampMillis::new(get_i64("timestamp")?),
            version: object
                .get("version")
                .and_then(|v| v.as_text())
                .map(|t| t.as_text().into_owned())
                .unwrap_or_else(|| String::from("1.0")),
        })
    }
}

impl fmt::Debug for PersistedTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PersistedTask")
            .field("task_id", &self.task_id)
            .field("status", &self.status)
            .finish()
    }
}

impl Clone for PersistedTask {
    fn clone(&self) -> Self {
        PersistedTask {
            task_id: self.task_id.clone(),
            required_cpu_cores: self.required_cpu_cores,
            required_gpu_devices: self.required_gpu_devices,
            required_ram: self.required_ram,
            timeout: self.timeout,
            priority: self.priority,
            status: self.status,
            created_at: self.created_at,
            assignment: self.assignment.clone(),
            execution: self.execution,
            outcome: self.outcome.clone(),
            payload_length: self.payload_length,
            payload: self.payload.clone(),
            target_nodes: self.target_nodes.clone(),
        }
    }
}

impl PartialEq for PersistedTask {
    fn eq(&self, other: &Self) -> bool {
        self.task_id == other.task_id
            && self.required_cpu_cores == other.required_cpu_cores
            && self.required_gpu_devices == other.required_gpu_devices
            && self.required_ram == other.required_ram
            && self.timeout == other.timeout
            && self.priority == other.priority
            && self.status == other.status
            && self.created_at == other.created_at
            && self.assignment == other.assignment
            && self.execution == other.execution
            && self.outcome == other.outcome
            && self.payload_length == other.payload_length
            && self.payload == other.payload
            && self.target_nodes == other.target_nodes
    }
}

impl Eq for PersistedTask {}

impl std::hash::Hash for PersistedTask {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.task_id.hash(state);
        self.required_cpu_cores.hash(state);
        self.required_gpu_devices.hash(state);
        self.required_ram.hash(state);
        self.timeout.hash(state);
        self.priority.hash(state);
        self.status.hash(state);
        self.created_at.hash(state);
        self.assignment.hash(state);
        self.execution.hash(state);
        self.outcome.hash(state);
        self.payload_length.hash(state);
        self.payload.hash(state);
        self.target_nodes.hash(state);
    }
}

impl Default for PersistedTask {
    fn default() -> Self {
        PersistedTask {
            task_id: TaskId::default(),
            required_cpu_cores: CpuCoreCount::default(),
            required_gpu_devices: GpuDeviceCount::default(),
            required_ram: RamKilobytes::default(),
            timeout: TimeoutMillis::default(),
            priority: PriorityLevel::default(),
            status: TaskStatus::default(),
            created_at: TimestampMillis::default(),
            assignment: AssignmentState::default(),
            execution: ExecutionWindow::default(),
            outcome: TaskOutcome::default(),
            payload_length: dcn_base::measures::ByteLength::default(),
            payload: BytePayload::empty(),
            target_nodes: TargetSelection::default(),
        }
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes.iter() {
        text.push(DIGITS[(byte >> 4) as usize] as char);
        text.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    text
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let raw = text.as_bytes();
    if raw.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(raw.len() / 2);
    let mut index = 0;
    while index < raw.len() {
        let high = hex_value(raw[index])?;
        let low = hex_value(raw[index + 1])?;
        bytes.push((high << 4) | low);
        index += 2;
    }
    Some(bytes)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn join_target_nodes(selection: &TargetSelection) -> String {
    match selection {
        TargetSelection::AnyNode => String::new(),
        TargetSelection::OnlyNodes(list) => list
            .iter()
            .map(|node_id| node_id.as_text())
            .collect::<Vec<String>>()
            .join(","),
    }
}

fn parse_target_nodes(text: &str) -> TargetSelection {
    let ids: Vec<NodeId> = text
        .split(',')
        .filter(|part| !part.is_empty())
        .map(NodeId::from_text)
        .collect();
    if ids.is_empty() {
        TargetSelection::AnyNode
    } else {
        TargetSelection::OnlyNodes(dcn_base::ids::NodeIdList::from_ids(ids))
    }
}

impl fmt::Debug for PersistedNetworkState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PersistedNetworkState")
            .field("node_count", &self.node_count)
            .field("task_count", &self.task_count)
            .finish()
    }
}

impl Clone for PersistedNetworkState {
    fn clone(&self) -> Self {
        PersistedNetworkState {
            node_count: self.node_count,
            task_count: self.task_count,
            timestamp: self.timestamp,
            version: self.version.clone(),
        }
    }
}

impl PartialEq for PersistedNetworkState {
    fn eq(&self, other: &Self) -> bool {
        self.node_count == other.node_count
            && self.task_count == other.task_count
            && self.timestamp == other.timestamp
            && self.version == other.version
    }
}

impl Eq for PersistedNetworkState {}

impl std::hash::Hash for PersistedNetworkState {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_count.hash(state);
        self.task_count.hash(state);
        self.timestamp.hash(state);
        self.version.hash(state);
    }
}

impl Default for PersistedNetworkState {
    fn default() -> Self {
        PersistedNetworkState {
            node_count: 0,
            task_count: 0,
            timestamp: TimestampMillis::default(),
            version: String::from("1.0"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PersistedTask;
    use dcn_base::bytes::BytePayload;
    use dcn_base::ids::NodeId;
    use dcn_base::ids::NodeIdList;
    use dcn_base::ids::TaskId;
    use dcn_base::measures::CpuCoreCount;
    use dcn_base::measures::GpuDeviceCount;
    use dcn_base::measures::PriorityLevel;
    use dcn_base::measures::RamKilobytes;
    use dcn_base::measures::TimestampMillis;
    use dcn_base::measures::TimeoutMillis;
    use dcn_model::requirements::TaskResourceRequirements;
    use dcn_model::task::ComputeTask;
    use dcn_model::task::TargetSelection;

    #[test]
    fn payload_and_targets_round_trip() {
        let mut task = ComputeTask::queued(
            TaskId::from_text("task-1"),
            BytePayload::new(vec![1, 2, 3, 200]),
            TaskResourceRequirements::new(
                CpuCoreCount::new(2),
                GpuDeviceCount::ZERO,
                RamKilobytes::new(1024),
            ),
            TimeoutMillis::new(5000),
            PriorityLevel::new(3),
            TimestampMillis::new(42),
        );
        let mut list = NodeIdList::empty();
        list.push(NodeId::from_text("node-a"));
        list.push(NodeId::from_text("node-b"));
        task.target_nodes = TargetSelection::OnlyNodes(list);

        let record = PersistedTask::from_task(&task);
        let text = record.to_json_text();
        let parsed = PersistedTask::from_json_text(text.as_str()).unwrap();
        let restored = parsed.to_task();

        assert_eq!(restored.payload, BytePayload::new(vec![1, 2, 3, 200]));
        assert_eq!(restored.target_nodes, task.target_nodes);
        assert_eq!(restored.id, task.id);
    }

    #[test]
    fn missing_payload_fields_still_load() {
        let text = "{\"id\":\"t\",\"required_cpu_cores\":1,\"required_gpu_devices\":0,\"required_ram_mb\":1,\"timeout_ms\":10,\"priority\":5,\"status\":1,\"created_at\":1,\"assigned_to\":\"\",\"started_at\":0,\"completed_at\":0,\"payload_len\":0}";
        let parsed = PersistedTask::from_json_text(text).unwrap();
        let task = parsed.to_task();
        assert!(task.payload.is_empty());
        assert_eq!(task.target_nodes, TargetSelection::AnyNode);
    }
}
