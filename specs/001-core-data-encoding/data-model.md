# Data Model: Core Data Structures

**Feature**: `001-core-data-encoding`

## Core Types

### `Type` Enum
Represents a Solidity type.

```rust
pub enum Type {
    Elementary(ElementaryType),
    Mapping(Box<MappingType>),
    Array(Box<ArrayType>),
    Struct(StructRef),
    DynamicBytes,
    DynamicString,
    UserDefinedValueType(UserDefinedValueType),
}
```

### `ElementaryType`
```rust
pub struct ElementaryType {
    pub kind: PrimitiveKind,
    pub byte_size: u8,
}

pub enum PrimitiveKind {
    Uint,
    Int,
    Address,
    Bool,
    Bytes,
    // ... other primitives
}
```

### `MappingType`
```rust
pub struct MappingType {
    pub key: Type,
    pub value: Type,
}
```

### `ArrayType`
```rust
pub struct ArrayType {
    pub element: Type,
    pub length: ArrayLength,
}

pub enum ArrayLength {
    Fixed(u64),
    Dynamic,
}
```

### `StructRef`
```rust
pub struct StructRef {
    pub name: String,
    pub members: Vec<StructMember>,
}

pub struct StructMember {
    pub name: String,
    pub ty: Type,
}
```

## Contract IR

### `ContractIR`
```rust
pub struct ContractIR {
    pub name: String,
    pub inheritance: InheritanceInfo,
    pub state_variables: Vec<StateVariableIR>,
    pub functions: Vec<FunctionIR>,
    pub constructor: Option<FunctionIR>,
}
```

### `StateVariableIR`
```rust
pub struct StateVariableIR {
    pub name: String,
    pub ty: Type,
    pub defined_in: String,
    pub is_immutable: bool,
    pub is_constant: bool,
    pub source_loc: SourceLocation,
}
```

## Storage Layout

### `StorageLayout`
```rust
pub struct StorageLayout {
    pub layout: HashMap<String, StorageLocation>,
    pub dynamic_slots: Vec<DynamicSlotReference>,
}
```

### `StorageLocation`
```rust
pub struct StorageLocation {
    pub slot: alloy_primitives::U256,
    pub offset: u8,
    pub size_bytes: u16,
}
```

### `DynamicSlotReference`
```rust
pub struct DynamicSlotReference {
    pub variable_name: String,
    pub base_slot: alloy_primitives::U256,
    pub kind: DynamicKind,
}

pub enum DynamicKind {
    Mapping,
    Array,
}
```

## Analysis

### `KeySource`
```rust
pub enum KeySource {
    Constant(Vec<u8>),
    FunctionArgument(usize), // index
    EnvironmentVariable(EnvVar),
    EventLog(EventLogRef),
    OneOf(Vec<KeySource>),
    Unknown,
}
```

## Common

### `SourceLocation`
```rust
pub struct SourceLocation {
    pub file_id: usize,
    pub start: usize,
    pub end: usize,
}
```
