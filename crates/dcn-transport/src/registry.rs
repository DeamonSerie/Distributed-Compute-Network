//! A registry of live node connections.

use std::fmt;
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::Mutex;

use dcn_base::ids::NodeId;
use dcn_runtime::locking::Lock;

use crate::error::TransportError;

/// A shared, lockable TCP stream.

/// Holds the coordinator's connections to workers, keyed by node id. The map is
/// behind an `Arc`, so cloning the registry (one per connection handler) shares
/// one table rather than copying it.
pub struct ConnectionRegistry {
    connections: Arc<Lock<std::collections::HashMap<String, Arc<Mutex<TcpStream>>>>>,
}

impl ConnectionRegistry {
    pub fn new() -> ConnectionRegistry {
        ConnectionRegistry {
            connections: Arc::new(Lock::new(std::collections::HashMap::new())),
        }
    }

    pub fn register(&self, node_id: &NodeId, stream: TcpStream) {
        self.register_shared(node_id, Arc::new(Mutex::new(stream)));
    }

    /// Registers a connection whose write half is already shared with the
    /// connection handler, so all writes to the socket use one mutex.
    pub fn register_shared(&self, node_id: &NodeId, stream: Arc<Mutex<TcpStream>>) {
        let mut connections = self.connections.lock();
        connections.insert(node_id.as_text(), stream);
    }

    pub fn unregister(&self, node_id: &NodeId) {
        let mut connections = self.connections.lock();
        connections.remove(node_id.as_text().as_str());
    }

    pub fn get(&self, node_id: &NodeId) -> Option<Arc<Mutex<TcpStream>>> {
        self.connections
            .lock()
            .get(node_id.as_text().as_str())
            .cloned()
    }

    pub fn contains(&self, node_id: &NodeId) -> bool {
        self.connections
            .lock()
            .contains_key(node_id.as_text().as_str())
    }

    pub fn count(&self) -> usize {
        self.connections.lock().len()
    }

    pub fn node_ids(&self) -> Vec<NodeId> {
        self.connections
            .lock()
            .keys()
            .map(|key| NodeId::from_text(key.as_str()))
            .collect()
    }

    pub fn send_frame(
        &self,
        node_id: &NodeId,
        payload: &dcn_base::bytes::BytePayload,
    ) -> std::result::Result<(), TransportError> {
        let stream = self.get(node_id).ok_or_else(|| TransportError::UnknownNode {
            node_id: node_id.as_text(),
        })?;
        let mut guard = stream.lock().map_err(|_| TransportError::SendFailed {
            detail: String::from("poisoned connection"),
        })?;
        crate::tcp::TcpStreamIO::write_frame(&mut guard, payload)
    }

    pub fn remove_all(&self) {
        self.connections.lock().clear();
    }
}

impl fmt::Debug for ConnectionRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectionRegistry")
            .field("connections", &self.count())
            .finish()
    }
}

impl Clone for ConnectionRegistry {
    fn clone(&self) -> Self {
        ConnectionRegistry {
            connections: Arc::clone(&self.connections),
        }
    }
}

impl PartialEq for ConnectionRegistry {
    fn eq(&self, other: &Self) -> bool {
        self.count() == other.count()
    }
}

impl Eq for ConnectionRegistry {}

impl std::hash::Hash for ConnectionRegistry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.count().hash(state);
    }
}

impl Default for ConnectionRegistry {
    fn default() -> Self {
        ConnectionRegistry::new()
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectionRegistry;
    use dcn_base::ids::NodeId;
    use std::net::TcpListener;
    use std::net::TcpStream;

    #[test]
    fn clones_share_one_connection_table() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let client = TcpStream::connect(address).unwrap();
        let (server, _) = listener.accept().unwrap();

        let registry = ConnectionRegistry::new();
        let clone = registry.clone();
        let node_id = NodeId::from_text("n1");
        registry.register(&node_id, server);

        // A clone sees the registration the original made.
        assert!(clone.contains(&node_id));
        clone.unregister(&node_id);
        assert!(!registry.contains(&node_id));

        drop(client);
    }
}
