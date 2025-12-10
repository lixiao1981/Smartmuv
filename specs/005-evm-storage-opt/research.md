# Research: SmartMuv-EVM Storage Optimization

**Feature**: `005-evm-storage-opt`
**Status**: Completed

## Unknowns & Clarifications

### 1. Revm Integration & Versioning
- **Question**: Which version of `revm` should be used, and does the `Inspector` trait match the design doc?
- **Findings**: The design doc provides detailed code snippets for `revm` integration.
- **Decision**: Use `revm` (latest stable, e.g., v3.x or v4.x) and `alloy-primitives`. The `Inspector` trait implementation will follow the design doc's pattern: implementing `step`, `call`, and `call_end` to track storage and context.
- **Rationale**: `revm` is the standard for Rust-based EVM execution. `alloy-primitives` provides the necessary 256-bit types.

### 2. Handling `DELEGATECALL` Context
- **Question**: How to correctly attribute storage access during `DELEGATECALL`?
- **Findings**: `revm`'s `CallInputs` contains a `context.scheme` field which distinguishes `Call`, `CallCode`, `DelegateCall`, and `StaticCall`.
- **Decision**: Implement a `context_stack` in `StorageSniffer`.
    - On `Call`/`StaticCall`: Push `target_address`.
    - On `DelegateCall`/`CallCode`: Push the *current* context address (inherited from caller).
    - On `call_end`: Pop the stack.
- **Rationale**: This ensures that storage operations in a delegate call are recorded against the proxy's address (or whoever owns the storage), not the logic contract's address.

### 3. Packing Algorithm
- **Question**: Which algorithm to use for storage layout optimization?
- **Findings**: The problem is a "Weighted Bin Packing Problem" with constraints (alignment, size).
- **Decision**: Implement **Heuristic First-Fit Decreasing (FFD)**.
    1.  **Cluster**: Group variables by affinity (co-access).
    2.  **Sort**: By affinity -> size (descending) -> frequency (descending).
    3.  **Pack**: Place into the first slot that fits, respecting alignment.
- **Rationale**: FFD is a standard approximation algorithm for bin packing that performs well in practice and is computationally efficient ($O(N \log N)$).

### 4. Output Format
- **Question**: How to represent the optimized layout?
- **Decision**: Use a JSON format compatible with standard tools, but enriched with optimization metadata.
    ```json
    {
      "original_layout": { ... },
      "optimized_layout": {
        "variables": [
          { "name": "var1", "slot": "0x0", "offset": 0, "type": "uint256" },
          { "name": "var2", "slot": "0x1", "offset": 0, "type": "uint128" },
          { "name": "var3", "slot": "0x1", "offset": 16, "type": "uint128" }
        ],
        "gas_savings_estimate": 15000
      }
    }
    ```
- **Rationale**: JSON is easy to parse for the subsequent refactoring step (which is out of scope for this specific feature but part of the larger pipeline).

## Technology Choices

| Component | Choice | Rationale |
| :--- | :--- | :--- |
| **EVM Runtime** | `revm` | High performance, Inspector API, Rust-native. |
| **Primitives** | `alloy-primitives` | Standard for Ethereum types in Rust, optimized bitwise ops. |
| **Serialization** | `serde` + `serde_json` | Standard Rust serialization. |
| **Error Handling** | `thiserror` | Library-level error handling best practice. |

## Risks & Mitigations

- **Risk**: `revm` API changes frequently.
    - **Mitigation**: Pin dependencies in `Cargo.toml`.
- **Risk**: Hash collisions in reordered mappings.
    - **Mitigation**: The `StaticSlotPacker` will include a `CollisionDetector` that simulates the storage layout to ensure no overlaps.
- **Risk**: Inline assembly breaking optimizations.
    - **Mitigation**: The parser (from `smartmuv-parser`) will be used to detect `assembly` blocks and flag touched slots as "pinned".
