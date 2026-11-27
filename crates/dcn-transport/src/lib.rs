//! Transport: TCP frame IO, a connection registry, UDP discovery and
//! pnet-backed link metrics.

pub mod discovery;
pub mod error;
pub mod registry;
pub mod tcp;

pub use discovery::DiscoveryBeacon;
pub use discovery::DiscoveryTransport;
pub use error::TransportError as DiscoveryTransportError;
pub use discovery::InterfaceSampler;
pub use discovery::InterfaceSummary;
pub use discovery::ReceivedBeacon;
pub use discovery::ReceivedDatagram;
pub use discovery::list_interfaces;
pub use error::TransportError;
pub use registry::ConnectionRegistry;
pub use tcp::TcpFrameReader;
pub use tcp::TcpFrameWriter;
