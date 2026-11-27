//! Level-filtered logging.
//!
//! The Zig logger printed `[INFO] ...` to standard error unconditionally. The
//! level and the emitting component are explicit types here, and the minimum
//! level is configurable.

use std::fmt;

/// Severity of a log line, mirroring `std.Options.log_level`.
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_label(self) -> &'static str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }

    /// Mirroring `std.log`: `Debug` is emitted only when debug logging is on,
    /// everything else always is.
    pub fn allows(self, record_level: LogLevel) -> bool {
        match self {
            LogLevel::Debug => true,
            LogLevel::Info => !matches!(record_level, LogLevel::Debug),
            LogLevel::Warn => matches!(record_level, LogLevel::Warn | LogLevel::Error),
            LogLevel::Error => matches!(record_level, LogLevel::Error),
        }
    }
}

impl fmt::Debug for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LogLevel::{}", self.as_label())
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_label())
    }
}

impl Clone for LogLevel {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for LogLevel {}

impl PartialEq for LogLevel {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for LogLevel {}

impl PartialOrd for LogLevel {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LogLevel {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.severity_rank().cmp(&other.severity_rank())
    }
}

impl LogLevel {
    fn severity_rank(self) -> u8 {
        match self {
            LogLevel::Debug => 0,
            LogLevel::Info => 1,
            LogLevel::Warn => 2,
            LogLevel::Error => 3,
        }
    }
}

impl std::hash::Hash for LogLevel {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.severity_rank().hash(state);
    }
}

impl Default for LogLevel {
    fn default() -> Self {
        LogLevel::Info
    }
}

/// Which subsystem a log line came from, matching the Zig module names.
pub enum LogComponent {
    Main,
    Coordinator,
    Worker,
    Admin,
    Network,
    Protocol,
    State,
    Scheduler,
    Persistence,
    Metrics,
    Authentication,
    ResourceMonitor,
    Executor,
    Heartbeat,
    Configuration,
    Filesystem,
    Discovery,
}

impl LogComponent {
    pub fn as_label(self) -> &'static str {
        match self {
            LogComponent::Main => "main",
            LogComponent::Coordinator => "coordinator",
            LogComponent::Worker => "worker",
            LogComponent::Admin => "admin",
            LogComponent::Network => "network",
            LogComponent::Protocol => "protocol",
            LogComponent::State => "state",
            LogComponent::Scheduler => "scheduler",
            LogComponent::Persistence => "persistence",
            LogComponent::Metrics => "metrics",
            LogComponent::Authentication => "authentication",
            LogComponent::ResourceMonitor => "resource_monitor",
            LogComponent::Executor => "executor",
            LogComponent::Heartbeat => "heartbeat",
            LogComponent::Configuration => "config",
            LogComponent::Filesystem => "fs",
            LogComponent::Discovery => "discovery",
        }
    }
}

impl fmt::Debug for LogComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LogComponent::{}", self.as_label())
    }
}

impl fmt::Display for LogComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_label())
    }
}

impl Clone for LogComponent {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for LogComponent {}

impl PartialEq for LogComponent {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for LogComponent {}

impl std::hash::Hash for LogComponent {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for LogComponent {
    fn default() -> Self {
        LogComponent::Main
    }
}

/// Writes `[LEVEL] component: message` lines to standard error.
pub struct Logger {
    pub minimum_level: LogLevel,
    pub component: LogComponent,
}

impl Logger {
    pub fn new(minimum_level: LogLevel, component: LogComponent) -> Logger {
        Logger {
            minimum_level,
            component,
        }
    }

    pub fn for_component(component: LogComponent) -> Logger {
        Logger {
            minimum_level: LogLevel::Info,
            component,
        }
    }

    pub fn debug(&self, message: std::fmt::Arguments<'_>) {
        self.emit(LogLevel::Debug, message);
    }

    pub fn info(&self, message: std::fmt::Arguments<'_>) {
        self.emit(LogLevel::Info, message);
    }

    pub fn warn(&self, message: std::fmt::Arguments<'_>) {
        self.emit(LogLevel::Warn, message);
    }

    pub fn error(&self, message: std::fmt::Arguments<'_>) {
        self.emit(LogLevel::Error, message);
    }

    fn emit(&self, level: LogLevel, message: std::fmt::Arguments<'_>) {
        if !self.minimum_level.allows(level) {
            return;
        }
        // Standard error, like the Zig logger's `std.debug.print`.
        eprintln!("[{}] {}: {}", level.as_label(), self.component.as_label(), message);
    }

    pub fn with_minimum_level(&self, minimum_level: LogLevel) -> Logger {
        Logger {
            minimum_level,
            component: self.component,
        }
    }
}

impl fmt::Debug for Logger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Logger")
            .field("minimum_level", &self.minimum_level)
            .field("component", &self.component)
            .finish()
    }
}

impl Clone for Logger {
    fn clone(&self) -> Self {
        Logger {
            minimum_level: self.minimum_level,
            component: self.component,
        }
    }
}

impl PartialEq for Logger {
    fn eq(&self, other: &Self) -> bool {
        self.minimum_level == other.minimum_level && self.component == other.component
    }
}

impl Eq for Logger {}

impl std::hash::Hash for Logger {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.minimum_level.hash(state);
        self.component.hash(state);
    }
}

impl Default for Logger {
    fn default() -> Self {
        Logger {
            minimum_level: LogLevel::Info,
            component: LogComponent::Main,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LogComponent;
    use super::LogLevel;
    use super::Logger;

    #[test]
    fn debug_is_suppressed_at_info_level() {
        let level = LogLevel::Info;
        assert!(!level.allows(LogLevel::Debug));
        assert!(level.allows(LogLevel::Info));
        assert!(level.allows(LogLevel::Warn));
        assert!(level.allows(LogLevel::Error));
    }

    #[test]
    fn levels_are_ordered_by_severity() {
        assert!(LogLevel::Debug < LogLevel::Info);
        assert!(LogLevel::Warn < LogLevel::Error);
    }

    #[test]
    fn logger_keeps_its_component() {
        let logger = Logger::for_component(LogComponent::Scheduler);
        let filter = logger.with_minimum_level(LogLevel::Debug);
        assert_eq!(filter.component, LogComponent::Scheduler);
        assert_eq!(filter.minimum_level, LogLevel::Debug);
    }
}
