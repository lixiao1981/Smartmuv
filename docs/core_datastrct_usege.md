# Quickstart: Core Data Structures

**Feature**: `001-core-data-encoding`

This guide provides examples for developers integrating with `smartmuv-core`. These structures are the foundation for the Parser, Layout Engine, and Analysis modules.

## Installation

Add `smartmuv-core` to your `Cargo.toml`:

```toml
[dependencies]
smartmuv-core = { path = "../smartmuv-core" }
alloy-primitives = { version = "1.4.1", features = ["serde"] }
serde_json = "1.0"
```

## 1. Working with Types

The `Type` enum is the central building block for representing Solidity types.

### Creating Primitive Types

```rust
use smartmuv_core::types::{Type, ElementaryType, PrimitiveKind};

// uint256
let uint256 = Type::Elementary(ElementaryType {
    kind: PrimitiveKind::Uint,
    byte_size: 32,
});

// address
let address = Type::Elementary(ElementaryType {
    kind: PrimitiveKind::Address,
    byte_size: 20,
});
```

### Creating Complex Types (Mappings & Arrays)

```rust
use smartmuv_core::types::{Type, MappingType, ArrayType, ArrayLength};

// mapping(address => uint256)
let balance_mapping = Type::Mapping(Box::new(MappingType {
    key: address.clone(),
    value: uint256.clone(),
}));

// uint256[] (Dynamic Array)
let dynamic_array = Type::Array(Box::new(ArrayType {
    element: uint256.clone(),
    length: ArrayLength::Dynamic,
}));
```

### Validating Recursion Depth

Always validate depth when constructing types from untrusted input (e.g., parsed source code).

```rust
// Enforce a maximum depth of 64
if let Err(e) = balance_mapping.validate_depth(0, 64) {
    eprintln!("Type is too deep: {}", e);
}
```

## 2. Constructing Contract IR

The `ContractIR` struct represents the parsed structure of a smart contract.

```rust
use smartmuv_core::ir::{ContractIR, FunctionIR, StateVariableIR, InheritanceInfo};
use smartmuv_core::types::SourceLocation;

let contract = ContractIR {
    name: "MyToken".to_string(),
    inheritance: InheritanceInfo {
        base_contracts: vec!["ERC20".to_string()],
        linearization: vec!["MyToken".to_string(), "ERC20".to_string()],
    },
    state_variables: vec![
        StateVariableIR {
            name: "totalSupply".to_string(),
            ty: uint256.clone(),
            defined_in: "ERC20".to_string(),
            is_immutable: false,
            is_constant: false,
            source_loc: SourceLocation { file_id: 0, start: 100, end: 120 },
        }
    ],
    functions: vec![], // Add functions similarly
    constructor: None,
};
```

## 3. Defining Storage Layout

The `StorageLayout` struct maps variable names to their EVM storage slots.

```rust
use smartmuv_core::layout::{StorageLayout, StorageLocation};
use alloy_primitives::U256;
use std::collections::HashMap;

let mut layout_map = HashMap::new();

// Slot 0: owner (address, 20 bytes)
layout_map.insert("owner".to_string(), StorageLocation {
    slot: U256::from(0),
    offset: 0,
    size_bytes: 20,
});

// Slot 0: initialized (bool, 1 byte) - Packed next to owner
layout_map.insert("initialized".to_string(), StorageLocation {
    slot: U256::from(0),
    offset: 20,
    size_bytes: 1,
});

let layout = StorageLayout {
    layout: layout_map,
    dynamic_slots: vec![], // Add dynamic array/mapping references here
};
```

## 4. Serialization

All core structures implement `serde::Serialize` and `serde::Deserialize`. This is crucial for passing data between the Parser (Rust) and other tools, or saving analysis results.

```rust
// Serialize to JSON
let json_output = serde_json::to_string_pretty(&contract).unwrap();
println!("{}", json_output);

// Deserialize from JSON
let loaded_contract: ContractIR = serde_json::from_str(&json_output).unwrap();
```

## Next Steps for Developers

1.  **Parser Implementation**: Use `ContractIR` to store the result of parsing Solidity ASTs.
2.  **Layout Engine**: Use `Type` information to calculate `StorageLayout` (implementing the EVM storage rules).
3.  **Analysis**: Use `KeySource` to track where mapping keys come from during symbolic execution.
