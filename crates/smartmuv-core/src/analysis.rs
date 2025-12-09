use serde::{Deserialize, Serialize};

/// Represents an environment variable (e.g., `msg.sender`, `block.timestamp`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvVar {
    /// The name of the environment variable.
    pub name: String,
}

/// Represents a reference to an event log topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventLogRef {
    /// The name of the event.
    pub event_name: String,
    /// The index of the topic (0, 1, 2, 3).
    pub topic_index: usize,
}

/// Represents the source of a key used in a mapping or array access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeySource {
    /// A constant value.
    Constant(Vec<u8>),
    /// A function argument (by index).
    FunctionArgument(usize), // index
    /// An environment variable.
    EnvironmentVariable(EnvVar),
    /// An event log topic.
    EventLog(EventLogRef),
    /// One of multiple possible sources (e.g., from a conditional).
    OneOf(Vec<KeySource>),
    /// The source is unknown or too complex to determine.
    Unknown,
}
