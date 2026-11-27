//! Nominal identifier types.
//!
//! The Zig implementation passed `[]const u8` around for node ids, task ids,
//! sender ids and admin client ids. Each of those is a distinct construct and
//! gets a distinct type here.

use std::fmt;

/// Longest node id accepted on the wire (matches the Zig decoder's 256 byte cap).
pub const MAX_NODE_ID_LEN: usize = 256;
/// Longest task id accepted on the wire (matches the Zig decoder's 256 byte cap).
pub const MAX_TASK_ID_LEN: usize = 256;
/// Longest envelope sender id accepted on the wire (Zig used 1024).
pub const MAX_SENDER_ID_LEN: usize = 1024;
/// Longest admin client id accepted.
pub const MAX_ADMIN_CLIENT_ID_LEN: usize = 256;

/// Why an identifier was rejected.
pub enum IdValidationError {
    Empty,
    TooLong { limit: usize, found: usize },
}

impl IdValidationError {
    pub fn message(&self) -> String {
        match self {
            IdValidationError::Empty => String::from("identifier must not be empty"),
            IdValidationError::TooLong { limit, found } => format!(
                "identifier of {} bytes exceeds the {} byte limit",
                found, limit
            ),
        }
    }
}

impl fmt::Debug for IdValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdValidationError::Empty => write!(f, "IdValidationError::Empty"),
            IdValidationError::TooLong { limit, found } => write!(
                f,
                "IdValidationError::TooLong({} bytes, limit {})",
                found, limit
            ),
        }
    }
}

impl Clone for IdValidationError {
    fn clone(&self) -> Self {
        match self {
            IdValidationError::Empty => IdValidationError::Empty,
            IdValidationError::TooLong { limit, found } => IdValidationError::TooLong {
                limit: *limit,
                found: *found,
            },
        }
    }
}

impl PartialEq for IdValidationError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (IdValidationError::Empty, IdValidationError::Empty) => true,
            (
                IdValidationError::TooLong {
                    limit: left_limit,
                    found: left_found,
                },
                IdValidationError::TooLong {
                    limit: right_limit,
                    found: right_found,
                },
            ) => left_limit == right_limit && left_found == right_found,
            _ => false,
        }
    }
}

impl Eq for IdValidationError {}

impl std::hash::Hash for IdValidationError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            IdValidationError::Empty => 0u8.hash(state),
            IdValidationError::TooLong { limit, found } => {
                1u8.hash(state);
                limit.hash(state);
                found.hash(state);
            }
        }
    }
}

impl Default for IdValidationError {
    fn default() -> Self {
        IdValidationError::Empty
    }
}

impl fmt::Display for IdValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for IdValidationError {}

/// Identifies a compute node (a worker or the coordinator itself).
pub struct NodeId {
    pub bytes: Vec<u8>,
}

impl NodeId {
    pub fn new(bytes: Vec<u8>) -> NodeId {
        NodeId { bytes }
    }

    pub fn from_text(text: &str) -> NodeId {
        NodeId {
            bytes: text.as_bytes().to_vec(),
        }
    }

    pub fn parse(text: &str) -> std::result::Result<NodeId, IdValidationError> {
        let bytes = text.as_bytes().to_vec();
        if bytes.is_empty() {
            return Err(IdValidationError::Empty);
        }
        if bytes.len() > MAX_NODE_ID_LEN {
            return Err(IdValidationError::TooLong {
                limit: MAX_NODE_ID_LEN,
                found: bytes.len(),
            });
        }
        Ok(NodeId { bytes })
    }

    pub fn from_bytes(bytes: Vec<u8>) -> std::result::Result<NodeId, IdValidationError> {
        if bytes.is_empty() {
            return Err(IdValidationError::Empty);
        }
        if bytes.len() > MAX_NODE_ID_LEN {
            return Err(IdValidationError::TooLong {
                limit: MAX_NODE_ID_LEN,
                found: bytes.len(),
            });
        }
        Ok(NodeId { bytes })
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn as_text(&self) -> String {
        String::from_utf8_lossy(self.bytes.as_slice()).into_owned()
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl fmt::Debug for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeId({:?})", self.as_text())
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_text())
    }
}

impl Clone for NodeId {
    fn clone(&self) -> Self {
        NodeId {
            bytes: self.bytes.clone(),
        }
    }
}

impl PartialEq for NodeId {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for NodeId {}

impl PartialOrd for NodeId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for NodeId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl std::hash::Hash for NodeId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl Default for NodeId {
    fn default() -> Self {
        NodeId { bytes: Vec::new() }
    }
}

/// Identifies a unit of compute work.
pub struct TaskId {
    pub bytes: Vec<u8>,
}

impl TaskId {
    pub fn new(bytes: Vec<u8>) -> TaskId {
        TaskId { bytes }
    }

    pub fn from_text(text: &str) -> TaskId {
        TaskId {
            bytes: text.as_bytes().to_vec(),
        }
    }

    pub fn parse(text: &str) -> std::result::Result<TaskId, IdValidationError> {
        let bytes = text.as_bytes().to_vec();
        if bytes.is_empty() {
            return Err(IdValidationError::Empty);
        }
        if bytes.len() > MAX_TASK_ID_LEN {
            return Err(IdValidationError::TooLong {
                limit: MAX_TASK_ID_LEN,
                found: bytes.len(),
            });
        }
        Ok(TaskId { bytes })
    }

    pub fn from_bytes(bytes: Vec<u8>) -> std::result::Result<TaskId, IdValidationError> {
        if bytes.is_empty() {
            return Err(IdValidationError::Empty);
        }
        if bytes.len() > MAX_TASK_ID_LEN {
            return Err(IdValidationError::TooLong {
                limit: MAX_TASK_ID_LEN,
                found: bytes.len(),
            });
        }
        Ok(TaskId { bytes })
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn as_text(&self) -> String {
        String::from_utf8_lossy(self.bytes.as_slice()).into_owned()
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl fmt::Debug for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskId({:?})", self.as_text())
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_text())
    }
}

impl Clone for TaskId {
    fn clone(&self) -> Self {
        TaskId {
            bytes: self.bytes.clone(),
        }
    }
}

impl PartialEq for TaskId {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for TaskId {}

impl PartialOrd for TaskId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TaskId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl std::hash::Hash for TaskId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl Default for TaskId {
    fn default() -> Self {
        TaskId { bytes: Vec::new() }
    }
}

/// Identifies whoever put a message on the wire: a worker, the coordinator or an
/// admin client.
pub struct SenderId {
    pub bytes: Vec<u8>,
}

impl SenderId {
    pub fn new(bytes: Vec<u8>) -> SenderId {
        SenderId { bytes }
    }

    pub fn from_text(text: &str) -> SenderId {
        SenderId {
            bytes: text.as_bytes().to_vec(),
        }
    }

    pub fn parse(text: &str) -> std::result::Result<SenderId, IdValidationError> {
        let bytes = text.as_bytes().to_vec();
        if bytes.is_empty() {
            return Err(IdValidationError::Empty);
        }
        if bytes.len() > MAX_SENDER_ID_LEN {
            return Err(IdValidationError::TooLong {
                limit: MAX_SENDER_ID_LEN,
                found: bytes.len(),
            });
        }
        Ok(SenderId { bytes })
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn as_text(&self) -> String {
        String::from_utf8_lossy(self.bytes.as_slice()).into_owned()
    }

    pub fn from_node_id(node_id: &NodeId) -> SenderId {
        SenderId {
            bytes: node_id.as_bytes().to_vec(),
        }
    }

    pub fn matches_node(&self, node_id: &NodeId) -> bool {
        self.bytes == node_id.as_bytes()
    }
}

impl fmt::Debug for SenderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SenderId({:?})", self.as_text())
    }
}

impl fmt::Display for SenderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_text())
    }
}

impl Clone for SenderId {
    fn clone(&self) -> Self {
        SenderId {
            bytes: self.bytes.clone(),
        }
    }
}

impl PartialEq for SenderId {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for SenderId {}

impl std::hash::Hash for SenderId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl Default for SenderId {
    fn default() -> Self {
        SenderId { bytes: Vec::new() }
    }
}

/// Identifies an interactive or API admin client, e.g. `admin-cli`.
pub struct AdminClientId {
    pub bytes: Vec<u8>,
}

impl AdminClientId {
    pub fn from_text(text: &str) -> AdminClientId {
        AdminClientId {
            bytes: text.as_bytes().to_vec(),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn as_text(&self) -> String {
        String::from_utf8_lossy(self.bytes.as_slice()).into_owned()
    }

    pub fn to_sender_id(&self) -> SenderId {
        SenderId {
            bytes: self.bytes.clone(),
        }
    }
}

impl fmt::Debug for AdminClientId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdminClientId({:?})", self.as_text())
    }
}

impl fmt::Display for AdminClientId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_text())
    }
}

impl Clone for AdminClientId {
    fn clone(&self) -> Self {
        AdminClientId {
            bytes: self.bytes.clone(),
        }
    }
}

impl PartialEq for AdminClientId {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for AdminClientId {}

impl std::hash::Hash for AdminClientId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl Default for AdminClientId {
    fn default() -> Self {
        AdminClientId { bytes: Vec::new() }
    }
}

/// An ordered collection of node ids: admin compute targets, candidate lists,
/// dead-node reports.
pub struct NodeIdList {
    pub ids: Vec<NodeId>,
}

impl NodeIdList {
    pub fn empty() -> NodeIdList {
        NodeIdList { ids: Vec::new() }
    }

    pub fn from_ids(ids: Vec<NodeId>) -> NodeIdList {
        NodeIdList { ids }
    }

    pub fn push(&mut self, node_id: NodeId) {
        self.ids.push(node_id);
    }

    pub fn iter(&self) -> std::slice::Iter<'_, NodeId> {
        self.ids.iter()
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn contains(&self, node_id: &NodeId) -> bool {
        self.ids.iter().any(|candidate| candidate == node_id)
    }
}

impl fmt::Debug for NodeIdList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.ids.iter()).finish()
    }
}

impl Clone for NodeIdList {
    fn clone(&self) -> Self {
        NodeIdList {
            ids: self.ids.clone(),
        }
    }
}

impl PartialEq for NodeIdList {
    fn eq(&self, other: &Self) -> bool {
        self.ids == other.ids
    }
}

impl Eq for NodeIdList {}

impl std::hash::Hash for NodeIdList {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.ids.hash(state);
    }
}

impl Default for NodeIdList {
    fn default() -> Self {
        NodeIdList { ids: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::IdValidationError;
    use super::MAX_NODE_ID_LEN;
    use super::NodeId;
    use super::NodeIdList;
    use super::SenderId;
    use super::TaskId;

    #[test]
    fn identifiers_compare_by_bytes() {
        assert_eq!(NodeId::from_text("worker-001"), NodeId::from_text("worker-001"));
        assert_ne!(NodeId::from_text("worker-001"), NodeId::from_text("worker-002"));
        assert_eq!(TaskId::from_text("t-1").as_text(), "t-1");
    }

    #[test]
    fn empty_and_oversized_identifiers_are_rejected() {
        assert_eq!(NodeId::parse(""), Err(IdValidationError::Empty));
        let oversized = "x".repeat(MAX_NODE_ID_LEN + 1);
        let outcome = NodeId::parse(oversized.as_str());
        assert_eq!(
            outcome,
            Err(IdValidationError::TooLong {
                limit: MAX_NODE_ID_LEN,
                found: MAX_NODE_ID_LEN + 1
            })
        );
    }

    #[test]
    fn sender_id_matches_its_node() {
        let node_id = NodeId::from_text("worker-007");
        let sender = SenderId::from_node_id(&node_id);
        assert!(sender.matches_node(&node_id));
        assert!(!sender.matches_node(&NodeId::from_text("worker-008")));
    }

    #[test]
    fn node_id_list_behaves_like_a_set_of_ids() {
        let mut list = NodeIdList::empty();
        assert!(list.is_empty());
        list.push(NodeId::from_text("a"));
        list.push(NodeId::from_text("b"));
        assert_eq!(list.len(), 2);
        assert!(list.contains(&NodeId::from_text("b")));
        assert!(!list.contains(&NodeId::from_text("c")));
    }
}
