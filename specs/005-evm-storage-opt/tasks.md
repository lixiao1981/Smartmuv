# Tasks: SmartMuv-EVM Storage Optimization

**Feature Branch**: `005-evm-storage-opt`
**Spec**: [spec.md](spec.md)
**Plan**: [plan.md](plan.md)

## Dependencies

- **Phase 1 (Setup)** blocks **Phase 2 (Foundational)**
- **Phase 2 (Foundational)** blocks **Phase 3 (US1)** and **Phase 4 (US2)**
- **Phase 3 (US1)** and **Phase 4 (US2)** can be executed in parallel
- **Phase 3 (US1)** and **Phase 4 (US2)** block **Phase 5 (US3)**
- **Phase 5 (US3)** blocks **Phase 6 (Polish)**

## Phase 1: Setup

**Goal**: Initialize the new crate and project structure.

- [x] T001 Create `crates/smartmuv-evm` directory and `Cargo.toml` with dependencies (`revm`, `alloy-primitives`, `serde`, `thiserror`, `tracing`)
- [x] T002 Register `smartmuv-evm` in workspace `Cargo.toml`
- [x] T003 Create module structure: `src/lib.rs`, `src/error.rs`, `src/types.rs`, `src/sniffer.rs`, `src/packer.rs`, `src/utils.rs`

## Phase 2: Foundational

**Goal**: Define core data structures and error handling shared by all components.

- [x] T004 [P] Define `SmartmuvError` enum in `crates/smartmuv-evm/src/error.rs` using `thiserror`
- [x] T005 [P] Define `SlotTrace` and `AccessPattern` in `crates/smartmuv-evm/src/types.rs`
- [x] T006 [P] Define `ContractProfile` in `crates/smartmuv-evm/src/types.rs`
- [x] T007 [P] Define `OptimizationTarget` and `PackedSlot` in `crates/smartmuv-evm/src/types.rs`
- [x] T008 [P] Implement serialization/deserialization (Serde) for all types in `crates/smartmuv-evm/src/types.rs`

## Phase 3: User Story 1 - Analyze Storage Access Patterns

**Goal**: Implement `StorageSniffer` to trace EVM execution and record storage accesses.

- [x] T009 [US1] Implement `StorageSniffer` struct with `context_stack` in `crates/smartmuv-evm/src/sniffer.rs`
- [x] T010 [US1] Implement `revm::Inspector` trait for `StorageSniffer` (step, call, call_end) in `crates/smartmuv-evm/src/sniffer.rs`
- [x] T011 [US1] Implement `trace_read` logic to record SLOAD operations in `crates/smartmuv-evm/src/sniffer.rs`
- [x] T012 [US1] Implement `trace_write` logic to record SSTORE operations in `crates/smartmuv-evm/src/sniffer.rs`
- [x] T013 [US1] Implement `DELEGATECALL` context tracking logic in `crates/smartmuv-evm/src/sniffer.rs`
- [x] T014 [US1] Implement JSON-RPC trace parser (e.g., `debug_traceTransaction` format) in `crates/smartmuv-evm/src/utils.rs`
- [x] T015 [US1] Create integration test for `StorageSniffer` using `revm` in `crates/smartmuv-evm/tests/sniffer_test.rs`

## Phase 4: User Story 2 - Generate Optimized Storage Layout

**Goal**: Implement `StaticSlotPacker` to generate gas-optimized storage layouts.

- [x] T016 [US2] Implement `StaticSlotPacker` struct in `crates/smartmuv-evm/src/packer.rs`
- [x] T017 [US2] Implement sorting logic for `OptimizationTarget` (Affinity -> Size -> Frequency) in `crates/smartmuv-evm/src/packer.rs`
- [x] T018 [US2] Implement First-Fit Decreasing (FFD) bin packing algorithm in `crates/smartmuv-evm/src/packer.rs`
- [x] T019 [US2] Implement `CollisionDetector` to verify no slot overlaps in `crates/smartmuv-evm/src/packer.rs`
- [x] T020 [US2] Implement layout generation output (JSON) in `crates/smartmuv-evm/src/packer.rs`
- [x] T021 [US2] Create unit tests for packing algorithm in `crates/smartmuv-evm/tests/packer_test.rs`

## Phase 5: User Story 3 - Handle Proxy Contracts & Safety

**Goal**: Ensure safety for upgradeable contracts and complex types.

- [x] T022 [US3] Implement "Conservative Mode" in `StaticSlotPacker` to respect pinned slots in `crates/smartmuv-evm/src/packer.rs`
- [x] T023 [US3] Implement logic to anchor dynamic types (mappings/arrays) to their original slots in `crates/smartmuv-evm/src/packer.rs`
- [x] T024 [US3] Implement validation to ensure pinned variables (e.g., from assembly) are not moved in `crates/smartmuv-evm/src/packer.rs`
- [x] T025 [US3] Add test cases for incremental packing and pinned slots in `crates/smartmuv-evm/tests/packer_test.rs`

## Phase 6: Polish

**Goal**: Finalize CLI integration and documentation.

- [x] T026 Integrate `smartmuv-evm` into `smartmuv-cli` (add `analyze` and `optimize` commands) in `crates/smartmuv-cli/src/main.rs`
- [x] T027 Add documentation for `StorageSniffer` and `StaticSlotPacker` in `crates/smartmuv-evm/src/lib.rs`
- [x] T028 Create end-to-end test script (shell or rust) running analysis then optimization
- [x] T029 Create benchmarks for packing algorithm using `criterion` in `crates/smartmuv-evm/benches/packing_benchmark.rs`

## Implementation Strategy

- **MVP**: Focus on T001-T012 and T016-T020. This delivers the core value of tracing and packing.
- **Incremental**: Add T013 (DelegateCall) and T022-T024 (Safety) in the second iteration.
- **Parallel Execution**: US1 (Sniffer) and US2 (Packer) are largely independent and can be developed in parallel once Phase 2 (Types) is complete.

## Parallel Execution Examples

- **Developer A** works on **Phase 3 (US1)**: Implementing the `revm` Inspector and tracing logic.
- **Developer B** works on **Phase 4 (US2)**: Implementing the bin packing algorithm using mock data.
