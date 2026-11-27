//! The admin console command set: parsing, wire names and responses.
//!
//! The Zig implementation worked on a raw text payload and matched it against
//! string literals inside the coordinator. The command set, its argument shape
//! and its support level are explicit types here.

use std::fmt;

use crate::bytes::ByteString;
use crate::ids::NodeId;
use crate::ids::NodeIdList;
use crate::measures::PercentBasisPoints;

/// A command the admin console can issue.
pub enum AdminCommand {
    Help,
    ListNodes,
    SetNodeLimit,
    SetComputeTargets,
    GetNetworkStatus,
    GetNetworkMetrics,
    GetNodeMetrics,
    ViewTaskQueue,
    CancelTask,
    SetNodePriority,
    Exit,
}

impl AdminCommand {
    /// The text that goes on the wire, identical to the Zig spellings.
    pub fn wire_name(self) -> &'static str {
        match self {
            AdminCommand::Help => "help",
            AdminCommand::ListNodes => "list-nodes",
            AdminCommand::SetNodeLimit => "set-limit",
            AdminCommand::SetComputeTargets => "set-targets",
            AdminCommand::GetNetworkStatus => "status",
            AdminCommand::GetNetworkMetrics => "metrics",
            AdminCommand::GetNodeMetrics => "node-metrics",
            AdminCommand::ViewTaskQueue => "tasks",
            AdminCommand::CancelTask => "cancel-task",
            AdminCommand::SetNodePriority => "set-priority",
            AdminCommand::Exit => "exit",
        }
    }

    pub fn from_wire_name(text: &str) -> Option<AdminCommand> {
        match text {
            "help" => Some(AdminCommand::Help),
            "list-nodes" => Some(AdminCommand::ListNodes),
            "set-limit" => Some(AdminCommand::SetNodeLimit),
            "set-targets" => Some(AdminCommand::SetComputeTargets),
            "status" => Some(AdminCommand::GetNetworkStatus),
            "metrics" => Some(AdminCommand::GetNetworkMetrics),
            "node-metrics" => Some(AdminCommand::GetNodeMetrics),
            "tasks" => Some(AdminCommand::ViewTaskQueue),
            "cancel-task" => Some(AdminCommand::CancelTask),
            "set-priority" => Some(AdminCommand::SetNodePriority),
            "exit" | "quit" => Some(AdminCommand::Exit),
            _ => None,
        }
    }

    pub fn all() -> Vec<AdminCommand> {
        vec![
            AdminCommand::Help,
            AdminCommand::ListNodes,
            AdminCommand::SetNodeLimit,
            AdminCommand::SetComputeTargets,
            AdminCommand::GetNetworkStatus,
            AdminCommand::GetNetworkMetrics,
            AdminCommand::GetNodeMetrics,
            AdminCommand::ViewTaskQueue,
            AdminCommand::CancelTask,
            AdminCommand::SetNodePriority,
            AdminCommand::Exit,
        ]
    }

    /// Commands the console answers itself without talking to the coordinator.
    pub fn is_console_local(self) -> bool {
        matches!(self, AdminCommand::Help | AdminCommand::Exit)
    }

    /// How far the coordinator gets with this command. Every network command
    /// is implemented; only `help` and `exit` are answered locally.
    pub fn coordinator_support(self) -> CoordinatorSupport {
        match self {
            AdminCommand::Help | AdminCommand::Exit => CoordinatorSupport::ConsoleLocal,
            AdminCommand::ListNodes
            | AdminCommand::SetNodeLimit
            | AdminCommand::SetComputeTargets
            | AdminCommand::GetNetworkStatus
            | AdminCommand::GetNetworkMetrics
            | AdminCommand::GetNodeMetrics
            | AdminCommand::ViewTaskQueue
            | AdminCommand::CancelTask
            | AdminCommand::SetNodePriority => CoordinatorSupport::Implemented,
        }
    }

    pub fn required_arguments(self) -> AdminCommandArguments {
        match self {
            AdminCommand::SetNodeLimit => AdminCommandArguments::from_names(&["node", "percent"]),
            AdminCommand::SetComputeTargets => {
                AdminCommandArguments::from_names(&["node", "node", "..."])
            }
            AdminCommand::CancelTask => AdminCommandArguments::from_names(&["task"]),
            AdminCommand::SetNodePriority => {
                AdminCommandArguments::from_names(&["node", "priority"])
            }
            _ => AdminCommandArguments::empty(),
        }
    }
}

impl fmt::Debug for AdminCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdminCommand::{}", self.wire_name())
    }
}

impl fmt::Display for AdminCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.wire_name())
    }
}

impl Clone for AdminCommand {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for AdminCommand {}

impl PartialEq for AdminCommand {
    fn eq(&self, other: &Self) -> bool {
        self.wire_name() == other.wire_name()
    }
}

impl Eq for AdminCommand {}

impl std::hash::Hash for AdminCommand {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.wire_name().hash(state);
    }
}

impl Default for AdminCommand {
    fn default() -> Self {
        AdminCommand::Help
    }
}

/// Whether the coordinator implements a command, only acknowledges it, or does
/// not know it at all.
pub enum CoordinatorSupport {
    ConsoleLocal,
    Implemented,
    AcknowledgedOnly,
    Unsupported,
}

impl CoordinatorSupport {
    pub fn as_label(self) -> &'static str {
        match self {
            CoordinatorSupport::ConsoleLocal => "console-local",
            CoordinatorSupport::Implemented => "implemented",
            CoordinatorSupport::AcknowledgedOnly => "acknowledged-only",
            CoordinatorSupport::Unsupported => "unsupported",
        }
    }
}

impl fmt::Debug for CoordinatorSupport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CoordinatorSupport::{}", self.as_label())
    }
}

impl Clone for CoordinatorSupport {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for CoordinatorSupport {}

impl PartialEq for CoordinatorSupport {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for CoordinatorSupport {}

impl std::hash::Hash for CoordinatorSupport {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for CoordinatorSupport {
    fn default() -> Self {
        CoordinatorSupport::Unsupported
    }
}

/// The whitespace-separated arguments that followed a command name.
pub struct AdminCommandArguments {
    pub items: Vec<ByteString>,
}

impl AdminCommandArguments {
    pub fn empty() -> AdminCommandArguments {
        AdminCommandArguments { items: Vec::new() }
    }

    pub fn from_items(items: Vec<ByteString>) -> AdminCommandArguments {
        AdminCommandArguments { items }
    }

    pub fn from_names(names: &[&str]) -> AdminCommandArguments {
        AdminCommandArguments {
            items: names
                .iter()
                .map(|name| ByteString::from_text(name))
                .collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<ByteString> {
        self.items.get(index).cloned()
    }

    pub fn push(&mut self, item: ByteString) {
        self.items.push(item);
    }
}

impl fmt::Debug for AdminCommandArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.items.iter()).finish()
    }
}

impl Clone for AdminCommandArguments {
    fn clone(&self) -> Self {
        AdminCommandArguments {
            items: self.items.clone(),
        }
    }
}

impl PartialEq for AdminCommandArguments {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}

impl Eq for AdminCommandArguments {}

impl std::hash::Hash for AdminCommandArguments {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.items.hash(state);
    }
}

impl Default for AdminCommandArguments {
    fn default() -> Self {
        AdminCommandArguments { items: Vec::new() }
    }
}

/// A parsed command line: the command plus its arguments.
pub struct AdminCommandInvocation {
    pub command: AdminCommand,
    pub arguments: AdminCommandArguments,
}

impl AdminCommandInvocation {
    pub fn new(command: AdminCommand, arguments: AdminCommandArguments) -> AdminCommandInvocation {
        AdminCommandInvocation {
            command,
            arguments,
        }
    }

    /// Rebuilds the single-line text form the wire carries.
    pub fn to_wire_text(&self) -> String {
        let mut text = self.command.wire_name().to_string();
        for item in self.arguments.items.iter() {
            text.push(' ');
            text.push_str(item.as_text().as_ref());
        }
        text
    }

    /// The `set-limit <node> <percent>` argument pair, if this is that command.
    pub fn as_set_node_limit(
        &self,
    ) -> std::result::Result<SetNodeLimitArguments, AdminCommandParseError> {
        let node_text = self.arguments.get(0).ok_or_else(|| {
            AdminCommandParseError::MissingArgument {
                command: AdminCommand::SetNodeLimit,
                argument: String::from("node"),
            }
        })?;
        let percent_text = self.arguments.get(1).ok_or_else(|| {
            AdminCommandParseError::MissingArgument {
                command: AdminCommand::SetNodeLimit,
                argument: String::from("percent"),
            }
        })?;
        let percent = parse_percent(percent_text.as_text().as_ref()).ok_or_else(|| {
            AdminCommandParseError::InvalidArgument {
                command: AdminCommand::SetNodeLimit,
                argument: String::from("percent"),
                value: percent_text.as_text().into_owned(),
            }
        })?;
        Ok(SetNodeLimitArguments {
            node_id: NodeId::new(node_text.bytes.clone()),
            percent,
        })
    }

    /// The `set-targets <id>...` node list, if this is that command.
    pub fn as_set_compute_targets(&self) -> NodeIdList {
        NodeIdList::from_ids(
            self.arguments
                .items
                .iter()
                .map(|item| NodeId::new(item.bytes.clone()))
                .collect(),
        )
    }

    /// The `cancel-task <id>` argument, if this is that command.
    pub fn as_cancel_task(&self) -> std::result::Result<crate::ids::TaskId, AdminCommandParseError> {
        let task_text = self.arguments.get(0).ok_or_else(|| {
            AdminCommandParseError::MissingArgument {
                command: AdminCommand::CancelTask,
                argument: String::from("task"),
            }
        })?;
        Ok(crate::ids::TaskId::new(task_text.bytes.clone()))
    }
}

impl fmt::Debug for AdminCommandInvocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdminCommandInvocation")
            .field("command", &self.command)
            .field("arguments", &self.arguments)
            .finish()
    }
}

impl Clone for AdminCommandInvocation {
    fn clone(&self) -> Self {
        AdminCommandInvocation {
            command: self.command,
            arguments: self.arguments.clone(),
        }
    }
}

impl PartialEq for AdminCommandInvocation {
    fn eq(&self, other: &Self) -> bool {
        self.command == other.command && self.arguments == other.arguments
    }
}

impl Eq for AdminCommandInvocation {}

impl std::hash::Hash for AdminCommandInvocation {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.command.hash(state);
        self.arguments.hash(state);
    }
}

impl Default for AdminCommandInvocation {
    fn default() -> Self {
        AdminCommandInvocation {
            command: AdminCommand::Help,
            arguments: AdminCommandArguments::empty(),
        }
    }
}

/// The resolved arguments of `set-limit`.
pub struct SetNodeLimitArguments {
    pub node_id: NodeId,
    pub percent: PercentBasisPoints,
}

impl fmt::Debug for SetNodeLimitArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetNodeLimitArguments")
            .field("node_id", &self.node_id)
            .field("percent", &self.percent)
            .finish()
    }
}

impl Clone for SetNodeLimitArguments {
    fn clone(&self) -> Self {
        SetNodeLimitArguments {
            node_id: self.node_id.clone(),
            percent: self.percent,
        }
    }
}

impl PartialEq for SetNodeLimitArguments {
    fn eq(&self, other: &Self) -> bool {
        self.node_id == other.node_id && self.percent == other.percent
    }
}

impl Eq for SetNodeLimitArguments {}

impl std::hash::Hash for SetNodeLimitArguments {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node_id.hash(state);
        self.percent.hash(state);
    }
}

impl Default for SetNodeLimitArguments {
    fn default() -> Self {
        SetNodeLimitArguments {
            node_id: NodeId::default(),
            percent: PercentBasisPoints::default(),
        }
    }
}

/// Turns console text into a command invocation.
pub struct AdminCommandParser;

impl AdminCommandParser {
    /// Parses `trimmed` console input. Returns `Ok(None)` for a blank line,
    /// which the Zig REPL skipped.
    pub fn parse(
        input: &str,
    ) -> std::result::Result<Option<AdminCommandInvocation>, AdminCommandParseError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }

        let mut parts = trimmed.split_whitespace();
        let name = parts.next().ok_or(AdminCommandParseError::Empty)?;
        let command = AdminCommand::from_wire_name(name).ok_or_else(|| {
            AdminCommandParseError::UnknownCommand {
                name: name.to_string(),
            }
        })?;

        let mut arguments = AdminCommandArguments::empty();
        for part in parts {
            arguments.push(ByteString::from_text(part));
        }

        Ok(Some(AdminCommandInvocation::new(command, arguments)))
    }

    /// Parses the payload of an admin message that arrived on the wire.
    pub fn parse_wire_payload(
        payload: &str,
    ) -> std::result::Result<Option<AdminCommandInvocation>, AdminCommandParseError> {
        AdminCommandParser::parse(payload)
    }
}

/// The outcome flag carried by an admin response.
pub enum ResponseOutcome {
    Succeeded,
    Failed,
}

impl ResponseOutcome {
    pub fn as_label(self) -> &'static str {
        match self {
            ResponseOutcome::Succeeded => "succeeded",
            ResponseOutcome::Failed => "failed",
        }
    }
}

impl fmt::Debug for ResponseOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ResponseOutcome::{}", self.as_label())
    }
}

impl Clone for ResponseOutcome {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for ResponseOutcome {}

impl PartialEq for ResponseOutcome {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for ResponseOutcome {}

impl std::hash::Hash for ResponseOutcome {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for ResponseOutcome {
    fn default() -> Self {
        ResponseOutcome::Failed
    }
}

/// The response text as it will be shown to the operator.
pub struct ResponseBody {
    pub text: String,
}

impl ResponseBody {
    pub fn from_text(text: String) -> ResponseBody {
        ResponseBody { text }
    }

    pub fn as_str(&self) -> &str {
        self.text.as_str()
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

impl fmt::Debug for ResponseBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ResponseBody({:?})", self.text)
    }
}

impl Clone for ResponseBody {
    fn clone(&self) -> Self {
        ResponseBody {
            text: self.text.clone(),
        }
    }
}

impl PartialEq for ResponseBody {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for ResponseBody {}

impl std::hash::Hash for ResponseBody {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

impl Default for ResponseBody {
    fn default() -> Self {
        ResponseBody {
            text: String::new(),
        }
    }
}

/// An error message that may or may not be present.
pub enum OptionalErrorMessage {
    Absent,
    Present { text: String },
}

impl OptionalErrorMessage {
    pub fn is_present(&self) -> bool {
        matches!(self, OptionalErrorMessage::Present { .. })
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            OptionalErrorMessage::Absent => None,
            OptionalErrorMessage::Present { text } => Some(text.as_str()),
        }
    }
}

impl fmt::Debug for OptionalErrorMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OptionalErrorMessage::Absent => write!(f, "OptionalErrorMessage::Absent"),
            OptionalErrorMessage::Present { text } => {
                write!(f, "OptionalErrorMessage::Present({:?})", text)
            }
        }
    }
}

impl Clone for OptionalErrorMessage {
    fn clone(&self) -> Self {
        match self {
            OptionalErrorMessage::Absent => OptionalErrorMessage::Absent,
            OptionalErrorMessage::Present { text } => OptionalErrorMessage::Present {
                text: text.clone(),
            },
        }
    }
}

impl PartialEq for OptionalErrorMessage {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (OptionalErrorMessage::Absent, OptionalErrorMessage::Absent) => true,
            (
                OptionalErrorMessage::Present { text: left },
                OptionalErrorMessage::Present { text: right },
            ) => left == right,
            _ => false,
        }
    }
}

impl Eq for OptionalErrorMessage {}

impl std::hash::Hash for OptionalErrorMessage {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            OptionalErrorMessage::Absent => 0u8.hash(state),
            OptionalErrorMessage::Present { text } => {
                1u8.hash(state);
                text.hash(state);
            }
        }
    }
}

impl Default for OptionalErrorMessage {
    fn default() -> Self {
        OptionalErrorMessage::Absent
    }
}

/// A coordinator's answer to an admin command.
pub struct AdminCommandResponse {
    pub outcome: ResponseOutcome,
    pub body: ResponseBody,
    pub error_message: OptionalErrorMessage,
}

impl AdminCommandResponse {
    pub fn succeeded(body: ResponseBody) -> AdminCommandResponse {
        AdminCommandResponse {
            outcome: ResponseOutcome::Succeeded,
            body,
            error_message: OptionalErrorMessage::Absent,
        }
    }

    pub fn failed(error_message: String) -> AdminCommandResponse {
        AdminCommandResponse {
            outcome: ResponseOutcome::Failed,
            body: ResponseBody::from_text(error_message.clone()),
            error_message: OptionalErrorMessage::Present { text: error_message },
        }
    }
}

impl fmt::Debug for AdminCommandResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdminCommandResponse")
            .field("outcome", &self.outcome)
            .field("body", &self.body)
            .field("error_message", &self.error_message)
            .finish()
    }
}

impl Clone for AdminCommandResponse {
    fn clone(&self) -> Self {
        AdminCommandResponse {
            outcome: self.outcome,
            body: self.body.clone(),
            error_message: self.error_message.clone(),
        }
    }
}

impl PartialEq for AdminCommandResponse {
    fn eq(&self, other: &Self) -> bool {
        self.outcome == other.outcome
            && self.body == other.body
            && self.error_message == other.error_message
    }
}

impl Eq for AdminCommandResponse {}

impl std::hash::Hash for AdminCommandResponse {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.outcome.hash(state);
        self.body.hash(state);
        self.error_message.hash(state);
    }
}

impl Default for AdminCommandResponse {
    fn default() -> Self {
        AdminCommandResponse {
            outcome: ResponseOutcome::Failed,
            body: ResponseBody::default(),
            error_message: OptionalErrorMessage::Absent,
        }
    }
}

/// Why a command line could not be turned into an invocation.
pub enum AdminCommandParseError {
    Empty,
    UnknownCommand { name: String },
    MissingArgument { command: AdminCommand, argument: String },
    InvalidArgument {
        command: AdminCommand,
        argument: String,
        value: String,
    },
}

impl AdminCommandParseError {
    pub fn message(&self) -> String {
        match self {
            AdminCommandParseError::Empty => String::from("empty command"),
            AdminCommandParseError::UnknownCommand { name } => {
                format!("unknown command: {}", name)
            }
            AdminCommandParseError::MissingArgument { command, argument } => {
                format!("{} requires a {} argument", command.wire_name(), argument)
            }
            AdminCommandParseError::InvalidArgument {
                command,
                argument,
                value,
            } => format!(
                "{} received an invalid {} value: {}",
                command.wire_name(),
                argument,
                value
            ),
        }
    }
}

impl fmt::Debug for AdminCommandParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdminCommandParseError({:?})", self.message())
    }
}

impl Clone for AdminCommandParseError {
    fn clone(&self) -> Self {
        match self {
            AdminCommandParseError::Empty => AdminCommandParseError::Empty,
            AdminCommandParseError::UnknownCommand { name } => {
                AdminCommandParseError::UnknownCommand { name: name.clone() }
            }
            AdminCommandParseError::MissingArgument { command, argument } => {
                AdminCommandParseError::MissingArgument {
                    command: *command,
                    argument: argument.clone(),
                }
            }
            AdminCommandParseError::InvalidArgument {
                command,
                argument,
                value,
            } => AdminCommandParseError::InvalidArgument {
                command: *command,
                argument: argument.clone(),
                value: value.clone(),
            },
        }
    }
}

impl PartialEq for AdminCommandParseError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for AdminCommandParseError {}

impl std::hash::Hash for AdminCommandParseError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for AdminCommandParseError {
    fn default() -> Self {
        AdminCommandParseError::Empty
    }
}

impl fmt::Display for AdminCommandParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for AdminCommandParseError {}

/// Parses the percentage in a `set-limit` command, rejecting out-of-range input
/// the way the Zig console did.
pub fn parse_percent(text: &str) -> Option<PercentBasisPoints> {
    let value: f64 = text.parse().ok()?;
    if !value.is_finite() || value < 0.0 || value > 100.0 {
        return None;
    }
    Some(PercentBasisPoints::from_percent_f64(value))
}

#[cfg(test)]
mod tests {
    use super::AdminCommand;
    use super::AdminCommandParser;
    use super::CoordinatorSupport;
    use super::SetNodeLimitArguments;
    use crate::measures::PercentBasisPoints;

    #[test]
    fn parses_the_console_commands_the_zig_repl_accepted() {
        let invocation = AdminCommandParser::parse("list-nodes")
            .unwrap()
            .unwrap();
        assert_eq!(invocation.command, AdminCommand::ListNodes);
        assert!(invocation.arguments.is_empty());

        let padded = AdminCommandParser::parse("  tasks  ").unwrap().unwrap();
        assert_eq!(padded.command, AdminCommand::ViewTaskQueue);

        assert!(AdminCommandParser::parse("   ").unwrap().is_none());
        assert!(AdminCommandParser::parse("frobnicate").is_err());
    }

    #[test]
    fn quit_is_an_alias_of_exit() {
        assert_eq!(
            AdminCommandParser::parse("quit").unwrap().unwrap().command,
            AdminCommand::Exit
        );
    }

    #[test]
    fn set_limit_arguments_resolve() {
        let invocation = AdminCommandParser::parse("set-limit worker-001 80.0")
            .unwrap()
            .unwrap();
        let resolved = invocation.as_set_node_limit().unwrap();
        assert_eq!(
            resolved,
            SetNodeLimitArguments {
                node_id: crate::ids::NodeId::from_text("worker-001"),
                percent: PercentBasisPoints::from_percent_f64(80.0),
            }
        );
        assert!(AdminCommandParser::parse("set-limit worker-001")
            .unwrap()
            .unwrap()
            .as_set_node_limit()
            .is_err());
        assert!(AdminCommandParser::parse("set-limit worker-001 120")
            .unwrap()
            .unwrap()
            .as_set_node_limit()
            .is_err());
    }

    #[test]
    fn wire_text_round_trips() {
        let invocation = AdminCommandParser::parse("set-targets a b c")
            .unwrap()
            .unwrap();
        assert_eq!(invocation.to_wire_text(), "set-targets a b c");
        let reparsed = AdminCommandParser::parse(invocation.to_wire_text().as_str())
            .unwrap()
            .unwrap();
        assert_eq!(reparsed, invocation);
    }

    #[test]
    fn support_levels_match_the_coordinator() {
        assert_eq!(
            AdminCommand::SetNodeLimit.coordinator_support(),
            CoordinatorSupport::Implemented
        );
        assert_eq!(
            AdminCommand::ListNodes.coordinator_support(),
            CoordinatorSupport::Implemented
        );
        assert_eq!(
            AdminCommand::SetComputeTargets.coordinator_support(),
            CoordinatorSupport::Implemented
        );
        assert_eq!(
            AdminCommand::SetNodePriority.coordinator_support(),
            CoordinatorSupport::Implemented
        );
        assert_eq!(
            AdminCommand::Exit.coordinator_support(),
            CoordinatorSupport::ConsoleLocal
        );
        assert!(AdminCommand::Help.is_console_local());
    }
}
