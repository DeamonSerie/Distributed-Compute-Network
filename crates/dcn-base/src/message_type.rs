//! The message type byte that prefixes every encoded payload.

use std::fmt;

/// Wire discriminator carried in the first byte of a payload.
pub enum MessageType {
    Heartbeat,
    HeartbeatResponse,
    TaskAssignment,
    TaskResult,
    AdminCommand,
    AdminResponse,
    NodeDiscovery,
    NodeDiscoveryResponse,
}

impl MessageType {
    pub fn to_wire_u8(self) -> u8 {
        match self {
            MessageType::Heartbeat => 1,
            MessageType::HeartbeatResponse => 2,
            MessageType::TaskAssignment => 3,
            MessageType::TaskResult => 4,
            MessageType::AdminCommand => 5,
            MessageType::AdminResponse => 6,
            MessageType::NodeDiscovery => 7,
            MessageType::NodeDiscoveryResponse => 8,
        }
    }

    pub fn from_wire_u8(byte: u8) -> Option<MessageType> {
        match byte {
            1 => Some(MessageType::Heartbeat),
            2 => Some(MessageType::HeartbeatResponse),
            3 => Some(MessageType::TaskAssignment),
            4 => Some(MessageType::TaskResult),
            5 => Some(MessageType::AdminCommand),
            6 => Some(MessageType::AdminResponse),
            7 => Some(MessageType::NodeDiscovery),
            8 => Some(MessageType::NodeDiscoveryResponse),
            _ => None,
        }
    }

    pub fn all() -> Vec<MessageType> {
        vec![
            MessageType::Heartbeat,
            MessageType::HeartbeatResponse,
            MessageType::TaskAssignment,
            MessageType::TaskResult,
            MessageType::AdminCommand,
            MessageType::AdminResponse,
            MessageType::NodeDiscovery,
            MessageType::NodeDiscoveryResponse,
        ]
    }
}

impl fmt::Debug for MessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageType::Heartbeat => write!(f, "MessageType::Heartbeat"),
            MessageType::HeartbeatResponse => write!(f, "MessageType::HeartbeatResponse"),
            MessageType::TaskAssignment => write!(f, "MessageType::TaskAssignment"),
            MessageType::TaskResult => write!(f, "MessageType::TaskResult"),
            MessageType::AdminCommand => write!(f, "MessageType::AdminCommand"),
            MessageType::AdminResponse => write!(f, "MessageType::AdminResponse"),
            MessageType::NodeDiscovery => write!(f, "MessageType::NodeDiscovery"),
            MessageType::NodeDiscoveryResponse => write!(f, "MessageType::NodeDiscoveryResponse"),
        }
    }
}

impl fmt::Display for MessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_wire_u8())
    }
}

impl Clone for MessageType {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for MessageType {}

impl PartialEq for MessageType {
    fn eq(&self, other: &Self) -> bool {
        self.to_wire_u8() == other.to_wire_u8()
    }
}

impl Eq for MessageType {}

impl std::hash::Hash for MessageType {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.to_wire_u8().hash(state);
    }
}

impl Default for MessageType {
    fn default() -> Self {
        MessageType::Heartbeat
    }
}

#[cfg(test)]
mod tests {
    use super::MessageType;

    #[test]
    fn wire_bytes_round_trip_for_every_variant() {
        for message_type in MessageType::all() {
            let byte = message_type.to_wire_u8();
            assert_eq!(MessageType::from_wire_u8(byte), Some(message_type));
        }
    }

    #[test]
    fn wire_bytes_match_the_zig_enum_values() {
        assert_eq!(MessageType::Heartbeat.to_wire_u8(), 1);
        assert_eq!(MessageType::HeartbeatResponse.to_wire_u8(), 2);
        assert_eq!(MessageType::TaskAssignment.to_wire_u8(), 3);
        assert_eq!(MessageType::TaskResult.to_wire_u8(), 4);
        assert_eq!(MessageType::AdminCommand.to_wire_u8(), 5);
        assert_eq!(MessageType::AdminResponse.to_wire_u8(), 6);
        assert_eq!(MessageType::NodeDiscovery.to_wire_u8(), 7);
        assert_eq!(MessageType::NodeDiscoveryResponse.to_wire_u8(), 8);
        assert_eq!(MessageType::from_wire_u8(9), None);
        assert_eq!(MessageType::from_wire_u8(0), None);
    }
}
