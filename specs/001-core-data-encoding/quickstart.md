# Quickstart: Core Data Structures

**Feature**: `001-core-data-encoding`

## Usage

Add `smartmuv-core` to your dependencies.

```toml
[dependencies]
smartmuv-core = { path = "../smartmuv-core" }
alloy-primitives = "0.8"
```

### Defining a Type

```rust
use smartmuv_core::types::{Type, ElementaryType, PrimitiveKind};

let uint256 = Type::Elementary(ElementaryType {
    kind: PrimitiveKind::Uint,
    byte_size: 32,
});
```

### Creating a Storage Layout

```rust
use smartmuv_core::layout::{StorageLayout, StorageLocation};
use alloy_primitives::U256;
use std::collections::HashMap;

let mut layout_map = HashMap::new();
layout_map.insert("owner".to_string(), StorageLocation {
    slot: U256::ZERO,
    offset: 0,
    size_bytes: 20, // address
});

let layout = StorageLayout {
    layout: layout_map,
    dynamic_slots: vec![],
};
```

### Serialization

All types implement `serde::Serialize` and `serde::Deserialize`.

```rust
let json = serde_json::to_string(&layout).unwrap();
let decoded: StorageLayout = serde_json::from_str(&json).unwrap();
```
