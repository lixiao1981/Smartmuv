use crate::error::{Result, SmartmuvError};
use serde::{Deserialize, Serialize};

/// Represents a location in the source code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceLocation {
    /// The ID of the source file.
    pub file_id: usize,
    /// The starting byte offset.
    pub start: usize,
    /// The ending byte offset.
    pub end: usize,
}

impl Default for SourceLocation {
    fn default() -> Self {
        Self {
            file_id: 0,
            start: 0,
            end: 0,
        }
    }
}

/// The kind of a primitive Solidity type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveKind {
    /// Unsigned integer (uint8 to uint256).
    Uint,
    /// Signed integer (int8 to int256).
    Int,
    /// Ethereum address (20 bytes).
    Address,
    /// Boolean value.
    Bool,
    /// Dynamic byte array (bytes).
    Bytes,
    /// Fixed-size byte array (bytes1 to bytes32).
    FixedBytes(u8),
}

/// Represents an elementary (primitive) Solidity type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementaryType {
    /// The kind of primitive.
    pub kind: PrimitiveKind,
    /// The size in bytes (e.g., 32 for uint256).
    pub byte_size: u8,
}

/// The length of an array.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArrayLength {
    /// Fixed length array (e.g., `uint[5]`).
    Fixed(u64),
    /// Dynamic length array (e.g., `uint[]`).
    Dynamic,
}

/// Represents a Solidity array type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrayType {
    /// The type of elements in the array.
    pub element: Type,
    /// The length of the array.
    pub length: ArrayLength,
}

/// Represents a Solidity mapping type (mapping(Key => Value)).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MappingType {
    /// The key type.
    pub key: Type,
    /// The value type.
    pub value: Type,
}

/// A member of a struct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructMember {
    /// The name of the member.
    pub name: String,
    /// The type of the member.
    pub ty: Type,
}

/// Represents a reference to a Solidity struct definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructRef {
    /// The name of the struct.
    pub name: String,
    /// The members of the struct.
    pub members: Vec<StructMember>,
}

/// Represents a user-defined value type (UDVT).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserDefinedValueType {
    /// The name of the type.
    pub name: String,
    /// The underlying primitive type.
    pub underlying_type: Box<Type>,
}

/// Represents a reference to a Solidity enum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnumRef {
    /// The name of the enum.
    pub name: String,
}

/// Represents a reference to a Solidity contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractRef {
    /// The name of the contract.
    pub name: String,
}

/// Represents any Solidity type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Type {
    /// An elementary type (uint, address, etc.).
    Elementary(ElementaryType),
    /// A mapping type.
    Mapping(Box<MappingType>),
    /// An array type.
    Array(Box<ArrayType>),
    /// A struct type.
    Struct(StructRef),
    /// An enum type.
    Enum(EnumRef),
    /// A contract type.
    Contract(ContractRef),
    /// An unresolved user-defined type name.
    UserDefined(String),
    /// Dynamic bytes (bytes).
    DynamicBytes,
    /// Dynamic string (string).
    DynamicString,
    /// A user-defined value type.
    UserDefinedValueType(UserDefinedValueType),
}

impl Type {
    /// Validates that the type recursion depth does not exceed the maximum allowed.
    ///
    /// # Arguments
    ///
    /// * `depth` - The current depth (start with 0).
    /// * `max_depth` - The maximum allowed depth.
    ///
    /// # Errors
    ///
    /// Returns `SmartmuvError::RecursionDepthExceeded` if the depth limit is breached.
    pub fn validate_depth(&self, depth: usize, max_depth: usize) -> Result<()> {
        if depth > max_depth {
            return Err(SmartmuvError::RecursionDepthExceeded(format!(
                "Max depth {}",
                max_depth
            )));
        }
        match self {
            Type::Mapping(m) => {
                m.key.validate_depth(depth + 1, max_depth)?;
                m.value.validate_depth(depth + 1, max_depth)?;
            }
            Type::Array(a) => {
                a.element.validate_depth(depth + 1, max_depth)?;
            }
            Type::Struct(s) => {
                for member in &s.members {
                    member.ty.validate_depth(depth + 1, max_depth)?;
                }
            }
            Type::UserDefinedValueType(u) => {
                u.underlying_type.validate_depth(depth + 1, max_depth)?;
            }
            _ => {}
        }
        Ok(())
    }
}
