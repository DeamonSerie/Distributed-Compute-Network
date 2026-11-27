//! Reading configuration from a JSON document or a file, with the same
//! field-by-field overlay `Config.loadFromFile` applied over the defaults.

use std::fmt;

use dcn_base::constants::MAX_JSON_PAYLOAD_SIZE;
use dcn_base::ids::NodeId;
use dcn_base::measures::ByteLength;
use dcn_base::measures::ContributionBasisPoints;
use dcn_base::measures::IntervalMillis;
use dcn_base::measures::PortNumber;
use dcn_base::measures::TimeoutMillis;
use dcn_base::network::HostName;
use dcn_base::roles::ProcessRole;
use dcn_codec::json::JsonObject;
use dcn_codec::json::JsonParser;
use dcn_codec::json::JsonValue;
use dcn_runtime::fs::FsRoot;

use crate::configuration::Configuration;
use crate::error::ConfigError;

/// Where a loaded configuration came from, for logging.
pub enum ConfigOrigin {
    Defaults,
    JsonText,
    File { path: String },
}

impl ConfigOrigin {
    pub fn label(&self) -> String {
        match self {
            ConfigOrigin::Defaults => String::from("built-in defaults"),
            ConfigOrigin::JsonText => String::from("inline JSON"),
            ConfigOrigin::File { path } => {
                let mut label = String::from("file ");
                label.push_str(path);
                label
            }
        }
    }
}

impl fmt::Debug for ConfigOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConfigOrigin({})", self.label())
    }
}

impl Clone for ConfigOrigin {
    fn clone(&self) -> Self {
        match self {
            ConfigOrigin::Defaults => ConfigOrigin::Defaults,
            ConfigOrigin::JsonText => ConfigOrigin::JsonText,
            ConfigOrigin::File { path } => ConfigOrigin::File { path: path.clone() },
        }
    }
}

impl PartialEq for ConfigOrigin {
    fn eq(&self, other: &Self) -> bool {
        self.label() == other.label()
    }
}

impl Eq for ConfigOrigin {}

impl std::hash::Hash for ConfigOrigin {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.label().hash(state);
    }
}

impl Default for ConfigOrigin {
    fn default() -> Self {
        ConfigOrigin::Defaults
    }
}

/// Builds `Configuration` values.
pub struct ConfigLoader;

impl ConfigLoader {
    pub fn defaults() -> Configuration {
        Configuration::defaults()
    }

    /// `Config.loadFromFile` for an in-memory document. Every field is optional
    /// and falls back to its default, as the Zig overlay did.
    pub fn from_json_text(text: &str) -> std::result::Result<Configuration, ConfigError> {
        let mut configuration = Configuration::defaults();
        let value = JsonParser::parse(text)?;
        let object = match value.as_object() {
            Some(object) => object.clone(),
            None => {
                return Err(ConfigError::WrongFieldType {
                    field: String::from("<document>"),
                    expected: String::from("a JSON object"),
                })
            }
        };

        if let Some(field) = object.get("role") {
            let text = expect_text(field, "role")?;
            configuration.role = ProcessRole::parse(text.as_str())?;
        }
        if let Some(field) = object.get("listen_port") {
            configuration.listen_port = PortNumber::new(expect_u16(field, "listen_port")?);
        }
        if let Some(field) = object.get("coordinator_host") {
            let text = expect_text(field, "coordinator_host")?;
            configuration.coordinator_host =
                HostName::parse(text.as_str()).map_err(|error| ConfigError::OutOfRange {
                    field: String::from("coordinator_host"),
                    detail: error.message(),
                })?;
        }
        if let Some(field) = object.get("coordinator_port") {
            configuration.coordinator_port = PortNumber::new(expect_u16(field, "coordinator_port")?);
        }
        if let Some(field) = object.get("node_id") {
            let text = expect_text(field, "node_id")?;
            configuration.node_id =
                NodeId::parse(text.as_str()).map_err(|error| ConfigError::OutOfRange {
                    field: String::from("node_id"),
                    detail: error.message(),
                })?;
        }
        if let Some(field) = object.get("contribution_percentage") {
            let fraction = expect_float(field, "contribution_percentage")?;
            configuration.contribution = ContributionBasisPoints::from_fraction_f64(fraction);
        }
        if let Some(field) = object.get("heartbeat_interval_ms") {
            configuration.heartbeat_interval = IntervalMillis::new(expect_u64(
                field,
                "heartbeat_interval_ms",
            )?);
        }
        if let Some(field) = object.get("heartbeat_timeout_ms") {
            configuration.heartbeat_timeout =
                TimeoutMillis::new(expect_u64(field, "heartbeat_timeout_ms")?);
        }
        if let Some(field) = object.get("admin_port") {
            configuration.admin_port = PortNumber::new(expect_u16(field, "admin_port")?);
        }
        if let Some(field) = object.get("discovery_port") {
            configuration.discovery_port = PortNumber::new(expect_u16(field, "discovery_port")?);
        }
        if let Some(field) = object.get("persist_directory") {
            let text = expect_text(field, "persist_directory")?;
            configuration.persist_directory = HostName::new(text);
        }
        if let Some(field) = object.get("executor_threads") {
            let count = expect_u64(field, "executor_threads")?;
            if count == 0 || count > 64 {
                return Err(ConfigError::OutOfRange {
                    field: String::from("executor_threads"),
                    detail: format!("{} is not between 1 and 64", count),
                });
            }
            configuration.executor_threads = count as usize;
        }
        Ok(configuration)
    }

    /// Reads a configuration file below `root`.
    pub fn from_file(
        root: &FsRoot,
        path: &str,
    ) -> std::result::Result<Configuration, ConfigError> {
        let text = root.read_text(path, ByteLength::from_usize(MAX_JSON_PAYLOAD_SIZE))?;
        ConfigLoader::from_json_text(text.as_str())
    }

    /// Reads `path` if it exists, otherwise returns the defaults. This is what
    /// the entry point uses, and it is the one place the "config file is
    /// optional" rule lives.
    pub fn load_or_default(
        root: &FsRoot,
        path: &str,
    ) -> std::result::Result<Configuration, ConfigError> {
        if !root.exists(path) {
            return Ok(Configuration::defaults());
        }
        ConfigLoader::from_file(root, path)
    }

    /// Reads `path` if it exists, otherwise the defaults, and reports which it
    /// was.
    pub fn load_with_origin(
        root: &FsRoot,
        path: &str,
    ) -> std::result::Result<(Configuration, ConfigOrigin), ConfigError> {
        if !root.exists(path) {
            return Ok((Configuration::defaults(), ConfigOrigin::Defaults));
        }
        let configuration = ConfigLoader::from_file(root, path)?;
        Ok((
            configuration,
            ConfigOrigin::File {
                path: path.to_string(),
            },
        ))
    }
}

impl fmt::Debug for ConfigLoader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConfigLoader")
    }
}

impl Clone for ConfigLoader {
    fn clone(&self) -> Self {
        ConfigLoader
    }
}

impl Copy for ConfigLoader {}

impl PartialEq for ConfigLoader {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for ConfigLoader {}

impl std::hash::Hash for ConfigLoader {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for ConfigLoader {
    fn default() -> Self {
        ConfigLoader
    }
}

fn expect_text(value: &JsonValue, field: &str) -> std::result::Result<String, ConfigError> {
    match value.as_text() {
        Some(text) => Ok(text.as_text().into_owned()),
        None => Err(ConfigError::WrongFieldType {
            field: field.to_string(),
            expected: String::from("a string"),
        }),
    }
}

fn expect_u64(value: &JsonValue, field: &str) -> std::result::Result<u64, ConfigError> {
    match value.as_integer() {
        Some(number) if number >= 0 => Ok(number as u64),
        _ => Err(ConfigError::WrongFieldType {
            field: field.to_string(),
            expected: String::from("a non-negative integer"),
        }),
    }
}

fn expect_u16(value: &JsonValue, field: &str) -> std::result::Result<u16, ConfigError> {
    let number = expect_u64(value, field)?;
    if number > u64::from(u16::MAX) {
        return Err(ConfigError::OutOfRange {
            field: field.to_string(),
            detail: format!("{} is above {}", number, u16::MAX),
        });
    }
    Ok(number as u16)
}

fn expect_float(value: &JsonValue, field: &str) -> std::result::Result<f64, ConfigError> {
    match value.as_float() {
        Some(number) => Ok(number),
        None => Err(ConfigError::WrongFieldType {
            field: field.to_string(),
            expected: String::from("a number"),
        }),
    }
}

/// Builds the JSON the loader reads, so tests and `--dump-config` share one
/// shape. Kept here rather than in the writer so keys stay in one place.
pub struct ConfigurationDocument;

impl ConfigurationDocument {
    pub fn to_json_value(configuration: &Configuration) -> JsonValue {
        let mut object = JsonObject::empty();
        object.insert_text("role", configuration.role.as_label());
        object.insert_integer("listen_port", i64::from(configuration.listen_port.as_u16()));
        object.insert_text("coordinator_host", configuration.coordinator_host.as_str());
        object.insert_integer(
            "coordinator_port",
            i64::from(configuration.coordinator_port.as_u16()),
        );
        object.insert_text("node_id", configuration.node_id.as_text().as_str());
        object.insert_float(
            "contribution_percentage",
            configuration.contribution.as_fraction_f64(),
        );
        object.insert_integer(
            "heartbeat_interval_ms",
            configuration.heartbeat_interval.as_u64() as i64,
        );
        object.insert_integer(
            "heartbeat_timeout_ms",
            configuration.heartbeat_timeout.as_u64() as i64,
        );
        object.insert_integer("admin_port", i64::from(configuration.admin_port.as_u16()));
        object.insert_integer(
            "discovery_port",
            i64::from(configuration.discovery_port.as_u16()),
        );
        object.insert_text("persist_directory", configuration.persist_directory.as_str());
        object.insert_integer("executor_threads", configuration.executor_threads as i64);
        JsonValue::Object(object)
    }
}

impl fmt::Debug for ConfigurationDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConfigurationDocument")
    }
}

impl Clone for ConfigurationDocument {
    fn clone(&self) -> Self {
        ConfigurationDocument
    }
}

impl Copy for ConfigurationDocument {}

impl PartialEq for ConfigurationDocument {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for ConfigurationDocument {}

impl std::hash::Hash for ConfigurationDocument {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for ConfigurationDocument {
    fn default() -> Self {
        ConfigurationDocument
    }
}

#[cfg(test)]
mod tests {
    use super::ConfigLoader;
    use crate::configuration::Configuration;
    use crate::error::ConfigError;
    use dcn_base::ids::NodeId;
    use dcn_base::measures::ContributionBasisPoints;
    use dcn_base::measures::IntervalMillis;
    use dcn_base::measures::PortNumber;
    use dcn_base::network::HostName;
    use dcn_base::roles::ProcessRole;
    use dcn_runtime::fs::FsRoot;

    #[test]
    fn defaults_match_the_zig_config_defaults() {
        let configuration = Configuration::defaults();
        assert_eq!(configuration.role, ProcessRole::Worker);
        assert_eq!(configuration.listen_port, PortNumber::new(9000));
        assert_eq!(configuration.coordinator_host, HostName::localhost());
        assert_eq!(configuration.coordinator_port, PortNumber::new(9000));
        assert_eq!(configuration.node_id, NodeId::from_text("default-node"));
        assert_eq!(configuration.contribution, ContributionBasisPoints::EIGHTY_PERCENT);
        assert_eq!(configuration.heartbeat_interval, IntervalMillis::new(2000));
        assert_eq!(configuration.heartbeat_timeout.as_u64(), 5000);
    }

    #[test]
    fn a_partial_document_overlays_the_defaults() {
        let configuration = ConfigLoader::from_json_text(
            r#"{"role":"coordinator","listen_port":9100,"node_id":"head","contribution_percentage":0.5}"#,
        )
        .unwrap();
        assert_eq!(configuration.role, ProcessRole::Coordinator);
        assert_eq!(configuration.listen_port, PortNumber::new(9100));
        assert_eq!(configuration.node_id, NodeId::from_text("head"));
        assert_eq!(configuration.contribution, ContributionBasisPoints::new(5000));
        // Untouched fields keep their defaults.
        assert_eq!(configuration.coordinator_port, PortNumber::new(9000));
        assert_eq!(configuration.heartbeat_interval, IntervalMillis::new(2000));
    }

    #[test]
    fn a_document_round_trips_through_the_writer_and_reader() {
        let mut original = Configuration::defaults();
        original.role = ProcessRole::Coordinator;
        original.node_id = NodeId::from_text("coord-7");
        original.admin_port = PortNumber::new(9101);
        original.executor_threads = 3;
        let value = super::ConfigurationDocument::to_json_value(&original);
        let text = dcn_codec::json::JsonWriter::compact(&value);
        assert_eq!(ConfigLoader::from_json_text(text.as_str()).unwrap(), original);
    }

    #[test]
    fn bad_documents_are_rejected() {
        assert!(matches!(
            ConfigLoader::from_json_text("[]").unwrap_err(),
            ConfigError::WrongFieldType { .. }
        ));
        assert!(matches!(
            ConfigLoader::from_json_text(r#"{"role":"tyrant"}"#).unwrap_err(),
            ConfigError::UnknownRole { .. }
        ));
        assert!(matches!(
            ConfigLoader::from_json_text(r#"{"listen_port":70000}"#).unwrap_err(),
            ConfigError::OutOfRange { .. }
        ));
        assert!(matches!(
            ConfigLoader::from_json_text(r#"{"node_id":42}"#).unwrap_err(),
            ConfigError::WrongFieldType { .. }
        ));
        assert!(matches!(
            ConfigLoader::from_json_text(r#"{"executor_threads":0}"#).unwrap_err(),
            ConfigError::OutOfRange { .. }
        ));
    }

    #[test]
    fn a_missing_file_falls_back_to_defaults() {
        let root = FsRoot::at("/tmp/opencode/dcn-config-tests");
        let configuration = ConfigLoader::load_or_default(&root, "absent.json").unwrap();
        assert_eq!(configuration, Configuration::defaults());
        let (with_origin, origin) = ConfigLoader::load_with_origin(&root, "absent.json").unwrap();
        assert_eq!(with_origin, Configuration::defaults());
        assert_eq!(origin, super::ConfigOrigin::Defaults);
    }
}
