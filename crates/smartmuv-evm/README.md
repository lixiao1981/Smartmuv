# SmartMuv EVM Storage Optimization

`smartmuv-evm` is a Rust crate designed to analyze EVM storage access patterns and generate gas-optimized storage layouts. It leverages `revm` for execution tracing and implements a weighted bin packing algorithm for layout optimization.

## Features

- **Storage Tracing**: Uses `revm::Inspector` to trace `SLOAD` and `SSTORE` operations during transaction execution.
- **Context Awareness**: Correctly handles `DELEGATECALL` to attribute storage accesses to the correct contract context.
- **Layout Optimization**: Implements a First-Fit Decreasing (FFD) algorithm to pack storage variables tightly.
- **Safety First**: Supports "Conservative Mode" to respect pinned slots (e.g., from assembly) and prevents collisions.

## Usage

### Add to Cargo.toml

```toml
[dependencies]
smartmuv-evm = { path = "../smartmuv-evm" }
```

### Analyzing Storage Access (Tracing)

```rust
use smartmuv_evm::sniffer::StorageSniffer;
use revm::Evm;

// ... setup revm db ...

let mut evm = Evm::builder()
    .with_db(db)
    .with_external_context(StorageSniffer::new())
    .append_handler_register(revm::inspector_handle_register)
    .build();

// ... execute transaction ...
let result = evm.transact();

// Access traces
let sniffer = evm.context.external;
let profile = sniffer.profiles.get(&contract_address).unwrap();
println!("Slot 0 accesses: {}", profile.slots.get(&U256::ZERO).unwrap().access_count);
```

### Optimizing Storage Layout

```rust
use smartmuv_evm::packer::StaticSlotPacker;
use smartmuv_evm::types::OptimizationTarget;

let targets = vec![
    OptimizationTarget {
        id: "var1".to_string(),
        bit_size: 128,
        alignment: 16,
        read_freq: 100,
        write_freq: 10,
        affinity_group: 0,
        is_pinned: false,
        pinned_slot: None,
        pinned_offset: None,
    },
    // ... more targets
];

let packer = StaticSlotPacker::new(targets);
let layout = packer.optimize().expect("Optimization failed");

// Verify no collisions
packer.verify_collisions(&layout).expect("Collision detected");
```

## Testing

Run unit and integration tests:

```bash
cargo test -p smartmuv-evm
```

Run benchmarks:

```bash
cargo bench -p smartmuv-evm
```
