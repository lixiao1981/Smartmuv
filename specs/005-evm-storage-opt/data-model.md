# Data Model: SmartMuv-EVM Storage Optimization

## Core Entities

### 1. SlotTrace
Represents the access history of a single storage slot during a set of transactions.

```rust
pub struct SlotTrace {
    /// The storage slot key (index).
    pub slot_key: U256,
    /// The value of the slot at the start of the trace.
    pub initial_value: U256,
    /// The value of the slot at the end of the trace.
    pub final_value: U256,
    /// Total number of times this slot was accessed.
    pub access_count: u32,
    /// Number of SLOAD operations.
    pub read_count: u32,
    /// Number of SSTORE operations.
    pub write_count: u32,
    /// Bytecode offset where the slot was first accessed.
    pub first_access_pc: usize,
    /// The access pattern observed.
    pub pattern: AccessPattern,
    /// Whether the slot was "cold" (not accessed in previous txs in the set) at start.
    pub is_cold_at_start: bool,
}

pub enum AccessPattern {
    ReadOnly,
    WriteOnly,
    ReadThenWrite,
    WriteThenRead,
}
```

### 2. ContractProfile
Aggregates storage traces for a specific contract address.

```rust
pub struct ContractProfile {
    /// The contract address.
    pub address: Address,
    /// Map of Slot Key -> Trace Data.
    pub slots: HashMap<U256, SlotTrace>,
    /// Hash of the contract bytecode (for version verification).
    pub code_hash: B256,
}
```

### 3. OptimizationTarget
Represents a state variable candidate for optimization.

```rust
pub struct OptimizationTarget {
    /// Unique identifier (e.g., "contractName.varName").
    pub id: String,
    /// Size in bits (e.g., 256 for uint256, 160 for address).
    pub bit_size: usize,
    /// Alignment requirement in bytes (usually 1, but can be higher).
    pub alignment: usize,
    /// Frequency of reads (from StorageSniffer).
    pub read_freq: u64,
    /// Frequency of writes (from StorageSniffer).
    pub write_freq: u64,
    /// Group ID for variables that are often accessed together.
    pub affinity_group: u32,
    /// If true, this variable cannot be moved (e.g., accessed by assembly).
    pub is_pinned: bool,
    /// If pinned, this is the required slot index.
    pub pinned_slot: Option<U256>,
    /// If pinned, this is the required offset.
    pub pinned_offset: Option<usize>,
}
```

### 4. PackedSlot
Represents a storage slot in the optimized layout.

```rust
pub struct PackedSlot {
    /// The assigned slot index.
    pub slot_index: U256,
    /// Number of bits currently used in this slot.
    pub used_bits: usize,
    /// List of variables packed into this slot: (Variable ID, Bit Offset).
    pub items: Vec<(String, usize)>,
}
```

### 5. StorageLayout
The final output structure.

```rust
pub struct StorageLayout {
    /// Map of Variable ID -> (Slot Index, Bit Offset).
    pub layout: HashMap<String, (U256, usize)>,
    /// Total estimated gas cost for the workload.
    pub estimated_gas: u64,
}
```
