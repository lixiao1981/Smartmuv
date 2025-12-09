use alloy_primitives::U256;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents the storage location of a state variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageLocation {
    /// The storage slot number.
    pub slot: U256,
    /// The byte offset within the slot (0-31).
    pub offset: u8,
    /// The size of the variable in bytes.
    pub size_bytes: u16,
}

/// The kind of dynamic storage variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DynamicKind {
    /// A mapping.
    Mapping,
    /// A dynamic array.
    Array,
}

/// A reference to a dynamic storage slot (e.g., for mappings or arrays).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DynamicSlotReference {
    /// The name of the variable.
    pub variable_name: String,
    /// The base slot where the length or placeholder is stored.
    pub base_slot: U256,
    /// The kind of dynamic variable.
    pub kind: DynamicKind,
}

/// Represents the storage layout of a contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageLayout {
    /// A map from variable name to its storage location.
    pub layout: HashMap<String, StorageLocation>,
    /// A list of dynamic slot references.
    pub dynamic_slots: Vec<DynamicSlotReference>,
}
