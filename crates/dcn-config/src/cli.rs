//! Command-line parsing: the role and an optional configuration path.
//!
//! `main.zig` read `argv[1]` as the role and ignored everything else. The extra
//! `--config <path>` flag is honoured here, and `--help` and `--version` are
//! recognised so the binary can answer them without starting a subsystem.

use std::fmt;

use dcn_base::bytes::ByteString;
use dcn_base::roles::ProcessRole;

use crate::error::ConfigError;

/// Where the configuration file should be read from.
pub enum ConfigPath {
    /// Look for `dcn.json` in the working directory.
    SearchDefault,
    /// Use this path.
    AtPath(ByteString),
}

impl ConfigPath {
    pub const DEFAULT_CONFIG_FILE_NAME: &'static str = "dcn.json";

    pub fn default_search() -> ConfigPath {
        ConfigPath::SearchDefault
    }

    pub fn at(path: &str) -> ConfigPath {
        ConfigPath::AtPath(ByteString::from_text(path))
    }

    /// The path to try, if there is one.
    pub fn resolve(&self) -> String {
        match self {
            ConfigPath::SearchDefault => String::from(ConfigPath::DEFAULT_CONFIG_FILE_NAME),
            ConfigPath::AtPath(path) => path.as_text().into_owned(),
        }
    }
}

impl fmt::Debug for ConfigPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConfigPath({})", self.resolve())
    }
}

impl Clone for ConfigPath {
    fn clone(&self) -> Self {
        match self {
            ConfigPath::SearchDefault => ConfigPath::SearchDefault,
            ConfigPath::AtPath(path) => ConfigPath::AtPath(path.clone()),
        }
    }
}

impl PartialEq for ConfigPath {
    fn eq(&self, other: &Self) -> bool {
        self.resolve() == other.resolve()
    }
}

impl Eq for ConfigPath {}

impl std::hash::Hash for ConfigPath {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.resolve().hash(state);
    }
}

impl Default for ConfigPath {
    fn default() -> Self {
        ConfigPath::default_search()
    }
}

/// What the process was asked to do.
pub struct CommandLine {
    pub role: ProcessRole,
    pub config_path: ConfigPath,
    pub show_help: bool,
    pub show_version: bool,
}

impl CommandLine {
    pub fn parse(arguments: &[String]) -> std::result::Result<CommandLine, ConfigError> {
        let mut command_line = CommandLine {
            role: ProcessRole::Worker,
            config_path: ConfigPath::default_search(),
            show_help: false,
            show_version: false,
        };
        let mut role_seen = false;
        let mut index = 1usize;
        while index < arguments.len() {
            let argument = arguments[index].as_str();
            if argument == "--help" || argument == "-h" {
                command_line.show_help = true;
                index += 1;
                continue;
            }
            if argument == "--version" || argument == "-V" {
                command_line.show_version = true;
                index += 1;
                continue;
            }
            if argument == "--config" || argument == "-c" {
                let value = arguments.get(index + 1).ok_or(ConfigError::UnknownFlag {
                    flag: String::from("--config without a path"),
                })?;
                command_line.config_path = ConfigPath::at(value.as_str());
                index += 2;
                continue;
            }
            if let Some(rest) = argument.strip_prefix("--config=") {
                command_line.config_path = ConfigPath::at(rest);
                index += 1;
                continue;
            }
            if argument.starts_with('-') {
                return Err(ConfigError::UnknownFlag {
                    flag: argument.to_string(),
                });
            }
            if !role_seen {
                command_line.role = ProcessRole::parse(argument)?;
                role_seen = true;
                index += 1;
                continue;
            }
            // Extra positional arguments are ignored, as Zig ignored them.
            index += 1;
        }
        if !role_seen && !command_line.show_help && !command_line.show_version {
            return Err(ConfigError::MissingRole);
        }
        Ok(command_line)
    }

    pub fn usage_text() -> String {
        let mut text = String::from("DCN - Distributed Compute Network\n");
        text.push_str("Usage: dcn <coordinator|worker|admin> [options]\n");
        text.push_str("Options:\n");
        text.push_str("  -c, --config <path>  read configuration from <path> (default dcn.json)\n");
        text.push_str("  -h, --help           print this help\n");
        text.push_str("  -V, --version        print the version\n");
        text
    }

    pub fn version_text() -> String {
        let mut text = String::from("dcn ");
        text.push_str(env!("CARGO_PKG_VERSION"));
        text.push('\n');
        text
    }
}

impl fmt::Debug for CommandLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandLine")
            .field("role", &self.role)
            .field("config_path", &self.config_path)
            .field("show_help", &self.show_help)
            .field("show_version", &self.show_version)
            .finish()
    }
}

impl Clone for CommandLine {
    fn clone(&self) -> Self {
        CommandLine {
            role: self.role,
            config_path: self.config_path.clone(),
            show_help: self.show_help,
            show_version: self.show_version,
        }
    }
}

impl PartialEq for CommandLine {
    fn eq(&self, other: &Self) -> bool {
        self.role == other.role
            && self.config_path == other.config_path
            && self.show_help == other.show_help
            && self.show_version == other.show_version
    }
}

impl Eq for CommandLine {}

impl std::hash::Hash for CommandLine {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.role.hash(state);
        self.config_path.hash(state);
        self.show_help.hash(state);
        self.show_version.hash(state);
    }
}

impl Default for CommandLine {
    fn default() -> Self {
        CommandLine {
            role: ProcessRole::Worker,
            config_path: ConfigPath::default_search(),
            show_help: false,
            show_version: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CommandLine;
    use super::ConfigPath;
    use crate::error::ConfigError;
    use dcn_base::roles::ProcessRole;

    fn arguments(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_string()).collect()
    }

    #[test]
    fn the_zig_invocation_still_works() {
        let command_line = CommandLine::parse(&arguments(&["dcn", "coordinator"])).unwrap();
        assert_eq!(command_line.role, ProcessRole::Coordinator);
        assert_eq!(command_line.config_path, ConfigPath::default_search());
    }

    #[test]
    fn a_config_path_is_recognised_in_both_spellings() {
        let spaced = CommandLine::parse(&arguments(&["dcn", "worker", "--config", "a.json"])).unwrap();
        assert_eq!(spaced.config_path, ConfigPath::at("a.json"));
        let joined = CommandLine::parse(&arguments(&["dcn", "worker", "--config=b.json"])).unwrap();
        assert_eq!(joined.config_path, ConfigPath::at("b.json"));
    }

    #[test]
    fn help_and_version_do_not_need_a_role() {
        let help = CommandLine::parse(&arguments(&["dcn", "--help"])).unwrap();
        assert!(help.show_help);
        let version = CommandLine::parse(&arguments(&["dcn", "-V"])).unwrap();
        assert!(version.show_version);
    }

    #[test]
    fn mistakes_are_reported() {
        assert_eq!(
            CommandLine::parse(&arguments(&["dcn"])).unwrap_err(),
            ConfigError::MissingRole
        );
        assert!(matches!(
            CommandLine::parse(&arguments(&["dcn", "overlord"])).unwrap_err(),
            ConfigError::UnknownRole { .. }
        ));
        assert!(matches!(
            CommandLine::parse(&arguments(&["dcn", "worker", "--nope"])).unwrap_err(),
            ConfigError::UnknownFlag { .. }
        ));
        assert!(matches!(
            CommandLine::parse(&arguments(&["dcn", "worker", "--config"])).unwrap_err(),
            ConfigError::UnknownFlag { .. }
        ));
    }

    #[test]
    fn usage_text_mentions_every_role() {
        let usage = CommandLine::usage_text();
        assert!(usage.contains("coordinator"));
        assert!(usage.contains("worker"));
        assert!(usage.contains("admin"));
    }
}
