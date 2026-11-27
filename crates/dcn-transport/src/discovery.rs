//! UDP discovery and pnet-backed interface/bandwidth sampling.

use std::fmt;
use std::net::SocketAddr;
use std::net::UdpSocket;
use std::time::Duration;
use std::time::Instant;

use dcn_base::ids::NodeId;
use dcn_base::measures::BandwidthKilobitsPerSecond;
use dcn_base::measures::PortNumber;
use dcn_protocol::messages::NodeDiscoveryAnnouncement;
use dcn_protocol::serialization::MessageCodec;

use crate::error::TransportError;

/// A discovery beacon: a node announcing itself to the coordinator.
pub struct DiscoveryBeacon {
    pub node_id: NodeId,
}

impl DiscoveryBeacon {
    pub fn new(node_id: NodeId) -> DiscoveryBeacon {
        DiscoveryBeacon { node_id }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        MessageCodec::encode_node_discovery(&NodeDiscoveryAnnouncement::new(self.node_id.clone()))
            .into_vec()
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<NodeId> {
        let payload = dcn_base::bytes::BytePayload::from_slice(bytes);
        MessageCodec::decode_node_discovery(&payload)
            .ok()
            .map(|announcement| announcement.node_id)
    }
}

impl fmt::Debug for DiscoveryBeacon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DiscoveryBeacon({})", self.node_id)
    }
}

impl Clone for DiscoveryBeacon {
    fn clone(&self) -> Self {
        DiscoveryBeacon {
            node_id: self.node_id.clone(),
        }
    }
}

impl PartialEq for DiscoveryBeacon {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id
    }
}

impl Eq for DiscoveryBeacon {}

impl std::hash::Hash for DiscoveryBeacon {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
    }
}

impl Default for DiscoveryBeacon {
    fn default() -> Self {
        DiscoveryBeacon {
            node_id: NodeId::default(),
        }
    }
}

/// One raw UDP datagram, with the address it came from.
pub struct ReceivedDatagram {
    pub bytes: Vec<u8>,
    pub from: SocketAddr,
}

impl ReceivedDatagram {
    pub fn new(bytes: Vec<u8>, from: SocketAddr) -> ReceivedDatagram {
        ReceivedDatagram { bytes, from }
    }
}

impl fmt::Debug for ReceivedDatagram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReceivedDatagram")
            .field("size", &self.bytes.len())
            .field("from", &self.from)
            .finish()
    }
}

impl Clone for ReceivedDatagram {
    fn clone(&self) -> Self {
        ReceivedDatagram {
            bytes: self.bytes.clone(),
            from: self.from,
        }
    }
}

impl PartialEq for ReceivedDatagram {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes && self.from == other.from
    }
}

impl Eq for ReceivedDatagram {}

impl std::hash::Hash for ReceivedDatagram {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
        self.from.hash(state);
    }
}

impl Default for ReceivedDatagram {
    fn default() -> Self {
        ReceivedDatagram {
            bytes: Vec::new(),
            from: SocketAddr::from(([0, 0, 0, 0], 0)),
        }
    }
}

/// A decoded discovery beacon plus the address that sent it, so the responder
/// can answer the sender directly.
pub struct ReceivedBeacon {
    pub node_id: NodeId,
    pub from: SocketAddr,
}

impl ReceivedBeacon {
    pub fn new(node_id: NodeId, from: SocketAddr) -> ReceivedBeacon {
        ReceivedBeacon { node_id, from }
    }
}

impl fmt::Debug for ReceivedBeacon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReceivedBeacon")
            .field("node_id", &self.node_id)
            .field("from", &self.from)
            .finish()
    }
}

impl Clone for ReceivedBeacon {
    fn clone(&self) -> Self {
        ReceivedBeacon {
            node_id: self.node_id.clone(),
            from: self.from,
        }
    }
}

impl PartialEq for ReceivedBeacon {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id && self.from == other.from
    }
}

impl Eq for ReceivedBeacon {}

impl std::hash::Hash for ReceivedBeacon {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.from.hash(state);
    }
}

impl Default for ReceivedBeacon {
    fn default() -> Self {
        ReceivedBeacon {
            node_id: NodeId::default(),
            from: SocketAddr::from(([0, 0, 0, 0], 0)),
        }
    }
}

/// UDP discovery transport, unprivileged (works without CAP_NET_RAW).
pub struct DiscoveryTransport {
    pub socket: UdpSocket,
    pub broadcast_target: SocketAddr,
}

impl DiscoveryTransport {
    pub fn bind(port: PortNumber) -> std::result::Result<DiscoveryTransport, TransportError> {
        DiscoveryTransport::bind_with_target(port, port)
    }

    /// Binds an ephemeral local port (for clients that only announce
    /// themselves) while still broadcasting to `target_port`.
    pub fn bind_ephemeral(
        target_port: PortNumber,
    ) -> std::result::Result<DiscoveryTransport, TransportError> {
        DiscoveryTransport::bind_with_target(PortNumber::new(0), target_port)
    }

    fn bind_with_target(
        local_port: PortNumber,
        target_port: PortNumber,
    ) -> std::result::Result<DiscoveryTransport, TransportError> {
        let socket = UdpSocket::bind(format!("0.0.0.0:{}", local_port.as_u16()))?;
        socket.set_broadcast(true)?;
        socket.set_read_timeout(Some(Duration::from_millis(100)))?;
        let broadcast_target: SocketAddr = format!("255.255.255.255:{}", target_port.as_u16())
            .parse()
            .map_err(|error: std::net::AddrParseError| TransportError::Io {
                detail: error.to_string(),
            })?;
        Ok(DiscoveryTransport {
            socket,
            broadcast_target,
        })
    }

    pub fn local_port(&self) -> std::result::Result<PortNumber, TransportError> {
        let address = self.socket.local_addr()?;
        Ok(PortNumber::new(address.port()))
    }

    pub fn send_beacon(&self, node_id: &NodeId) -> std::result::Result<(), TransportError> {
        let beacon = DiscoveryBeacon::new(node_id.clone());
        let bytes = beacon.to_bytes();
        self.send_to(bytes.as_slice(), self.broadcast_target)
    }

    /// Sends raw datagram bytes to `target`. Used to answer a beacon over the
    /// same socket it arrived on.
    pub fn send_to(
        &self,
        bytes: &[u8],
        target: SocketAddr,
    ) -> std::result::Result<(), TransportError> {
        self.socket.send_to(bytes, target)?;
        Ok(())
    }

    /// Receives one datagram, or `None` on the read timeout.
    pub fn receive_datagram(
        &self,
    ) -> std::result::Result<Option<ReceivedDatagram>, TransportError> {
        let mut buffer = [0u8; 4096];
        match self.socket.recv_from(&mut buffer) {
            Ok((size, from)) => Ok(Some(ReceivedDatagram::new(
                buffer[..size].to_vec(),
                from,
            ))),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => Ok(None),
            Err(error) => Err(TransportError::from(error)),
        }
    }

    pub fn receive_beacon(
        &self,
    ) -> std::result::Result<Option<ReceivedBeacon>, TransportError> {
        match self.receive_datagram()? {
            Some(datagram) => Ok(DiscoveryBeacon::from_bytes(datagram.bytes.as_slice())
                .map(|node_id| ReceivedBeacon::new(node_id, datagram.from))),
            None => Ok(None),
        }
    }

    pub fn close(self) {
        drop(self.socket);
    }
}

impl fmt::Debug for DiscoveryTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DiscoveryTransport({})", self.broadcast_target)
    }
}

/// pnet-backed interface enumeration and bandwidth sampling.
pub struct InterfaceSampler {
    previous: std::collections::HashMap<String, (u64, u64, Instant)>,
}

impl InterfaceSampler {
    pub fn new() -> InterfaceSampler {
        InterfaceSampler {
            previous: std::collections::HashMap::new(),
        }
    }

    /// Lists every interface pnet can see, including its addresses.
    pub fn list() -> Vec<InterfaceSummary> {
        list_interfaces()
    }

    /// Samples each interface's rx/tx counters and returns a per-interface
    /// kilobits-per-second estimate since the previous sample.
    pub fn sample(&mut self) -> Vec<(String, BandwidthKilobitsPerSecond)> {
        let mut results = Vec::new();
        let now = Instant::now();
        for interface in pnet::datalink::interfaces() {
            let name = interface.name.clone();
            let rx = read_counter(&name, "rx_bytes").unwrap_or(0);
            let tx = read_counter(&name, "tx_bytes").unwrap_or(0);
            let total = rx.saturating_add(tx);
            if let Some((previous_rx, previous_tx, previous_time)) = self.previous.get(&name) {
                let previous_total = (*previous_rx).saturating_add(*previous_tx);
                let elapsed = now.duration_since(*previous_time);
                let elapsed_ms = elapsed.as_millis() as u64;
                if elapsed_ms > 0 && total >= previous_total {
                    let delta_bytes = total - previous_total;
                    // kilobits per second = bytes * 8 / 1000 / seconds
                    let kbps = (delta_bytes as u128 * 8 * 1000) / (elapsed_ms as u128);
                    results.push((name.clone(), BandwidthKilobitsPerSecond::new(kbps as u64)));
                }
            }
            self.previous.insert(name, (rx, tx, now));
        }
        results
    }
}

impl fmt::Debug for InterfaceSampler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "InterfaceSampler({} tracked)", self.previous.len())
    }
}

impl Clone for InterfaceSampler {
    fn clone(&self) -> Self {
        InterfaceSampler {
            previous: self.previous.clone(),
        }
    }
}

impl PartialEq for InterfaceSampler {
    fn eq(&self, other: &Self) -> bool {
        self.previous.len() == other.previous.len()
    }
}

impl Eq for InterfaceSampler {}

impl std::hash::Hash for InterfaceSampler {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.previous.len().hash(state);
    }
}

impl Default for InterfaceSampler {
    fn default() -> Self {
        InterfaceSampler::new()
    }
}

/// Summary of one network interface, as pnet sees it.
pub struct InterfaceSummary {
    pub name: String,
    pub is_loopback: bool,
    pub is_up: bool,
    pub mac: Option<String>,
    pub addresses: Vec<String>,
}

impl InterfaceSummary {
    pub fn new(
        name: String,
        is_loopback: bool,
        is_up: bool,
        mac: Option<String>,
        addresses: Vec<String>,
    ) -> InterfaceSummary {
        InterfaceSummary {
            name,
            is_loopback,
            is_up,
            mac,
            addresses,
        }
    }
}

impl fmt::Debug for InterfaceSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InterfaceSummary")
            .field("name", &self.name)
            .field("is_loopback", &self.is_loopback)
            .field("is_up", &self.is_up)
            .field("mac", &self.mac)
            .field("addresses", &self.addresses)
            .finish()
    }
}

impl Clone for InterfaceSummary {
    fn clone(&self) -> Self {
        InterfaceSummary {
            name: self.name.clone(),
            is_loopback: self.is_loopback,
            is_up: self.is_up,
            mac: self.mac.clone(),
            addresses: self.addresses.clone(),
        }
    }
}

impl PartialEq for InterfaceSummary {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.is_loopback == other.is_loopback
            && self.is_up == other.is_up
            && self.mac == other.mac
            && self.addresses == other.addresses
    }
}

impl Eq for InterfaceSummary {}

impl std::hash::Hash for InterfaceSummary {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.is_loopback.hash(state);
        self.is_up.hash(state);
        self.mac.hash(state);
        self.addresses.hash(state);
    }
}

impl Default for InterfaceSummary {
    fn default() -> Self {
        InterfaceSummary {
            name: String::new(),
            is_loopback: false,
            is_up: false,
            mac: None,
            addresses: Vec::new(),
        }
    }
}

fn read_counter(interface: &str, counter: &str) -> Option<u64> {
    let path = format!("/sys/class/net/{}/statistics/{}", interface, counter);
    std::fs::read_to_string(path).ok()?.trim().parse::<u64>().ok()
}

/// Enumerates interfaces via pnet.
pub fn list_interfaces() -> Vec<InterfaceSummary> {
    pnet::datalink::interfaces()
        .into_iter()
        .map(|interface| {
            let name = interface.name.clone();
            let is_loopback = interface.is_loopback();
            let is_up = interface.is_up();
            let mac = interface.mac.map(|mac| mac.to_string());
            let addresses = interface.ips.iter().map(|ip| ip.to_string()).collect();
            InterfaceSummary::new(name, is_loopback, is_up, mac, addresses)
        })
        .collect()
}
