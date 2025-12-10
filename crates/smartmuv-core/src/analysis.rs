use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::types::{Type, SourceLocation};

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

// --- Symbol Table & Scoping ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolTable {
    pub scopes: Vec<Scope>,
    pub current_scope_index: usize,
    pub symbols: Vec<Symbol>, // Store all symbols here, referenced by SymbolId
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self {
            scopes: vec![Scope {
                symbols: HashMap::new(),
                parent_index: None,
                kind: ScopeKind::Global,
            }],
            current_scope_index: 0,
            symbols: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    pub symbols: HashMap<String, SymbolId>,
    pub parent_index: Option<usize>,
    pub kind: ScopeKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScopeKind {
    Global,
    Contract(String),
    Function(String),
    Block,
}

pub type SymbolId = usize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Symbol {
    Variable(VariableSymbol),
    Function(FunctionSymbol),
    Struct(StructSymbol),
    Enum(EnumSymbol),
    Contract(ContractSymbol),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariableSymbol {
    pub name: String,
    pub ty: Type,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionSymbol {
    pub name: String,
    pub params: Vec<Type>,
    pub returns: Vec<Type>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructSymbol {
    pub name: String,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnumSymbol {
    pub name: String,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractSymbol {
    pub name: String,
    pub loc: SourceLocation,
}
