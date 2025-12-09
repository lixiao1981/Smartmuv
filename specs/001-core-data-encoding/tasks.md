# Tasks: Core Data Structures

**Feature**: `001-core-data-encoding`
**Status**: Pending
**Spec**: [spec.md](./spec.md)

## Phase 1: Setup
**Goal**: Initialize the Rust crate and project structure.

- [x] T001 Initialize `smartmuv-core` crate in `crates/smartmuv-core`
- [x] T002 Add dependencies (`serde`, `alloy_primitives`, `thiserror`) to `crates/smartmuv-core/Cargo.toml`
- [x] T003 Create module files (`types.rs`, `ir.rs`, `layout.rs`, `analysis.rs`, `error.rs`) in `crates/smartmuv-core/src/`

## Phase 2: Foundational
**Goal**: Define shared types and error handling used across the library.

- [x] T004 Define `SmartmuvError` enum in `crates/smartmuv-core/src/error.rs`
- [x] T005 Define `SourceLocation` struct in `crates/smartmuv-core/src/types.rs` 

## Phase 3: Solidity Type System (User Story 1)
**Goal**: Implement the comprehensive type system supporting all Solidity types.
**Priority**: P1

- [x] T006 [P] [US1] Define `PrimitiveKind` and `ElementaryType` structs in `crates/smartmuv-core/src/types.rs`
- [x] T007 [P] [US1] Define `ArrayLength` enum and `ArrayType` struct in `crates/smartmuv-core/src/types.rs`
- [x] T008 [P] [US1] Define `MappingType` struct in `crates/smartmuv-core/src/types.rs`
- [x] T009 [P] [US1] Define `StructMember` and `StructRef` structs in `crates/smartmuv-core/src/types.rs`
- [x] T010 [P] [US1] Define `UserDefinedValueType` struct in `crates/smartmuv-core/src/types.rs`
- [x] T011 [US1] Define `Type` enum with `Box<T>` for recursive variants in `crates/smartmuv-core/src/types.rs`
- [x] T012 [US1] Implement `validate_depth` function to enforce nesting limit in `crates/smartmuv-core/src/types.rs`
- [x] T013 [US1] Create unit tests for type serialization in `crates/smartmuv-core/tests/types_test.rs`

## Phase 4: Contract IR (User Story 2)
**Goal**: Implement the intermediate representation for parsed contracts.
**Priority**: P1

- [x] T014 [P] [US2] Define `FunctionIR` struct in `crates/smartmuv-core/src/ir.rs`
- [x] T015 [P] [US2] Define `InheritanceInfo` struct in `crates/smartmuv-core/src/ir.rs`
- [x] T016 [US2] Define `StateVariableIR` struct using `Type` and `SourceLocation` in `crates/smartmuv-core/src/ir.rs`
- [x] T017 [US2] Define `ContractIR` struct in `crates/smartmuv-core/src/ir.rs`
- [x] T018 [US2] Create unit tests for IR structure in `crates/smartmuv-core/tests/ir_test.rs`

## Phase 5: Storage Layout (User Story 3)
**Goal**: Implement storage layout structures for EVM state mapping.
**Priority**: P1

- [x] T019 [P] [US3] Define `StorageLocation` struct using `alloy_primitives::U256` in `crates/smartmuv-core/src/layout.rs`
- [x] T020 [P] [US3] Define `DynamicKind` enum and `DynamicSlotReference` struct in `crates/smartmuv-core/src/layout.rs`
- [x] T021 [US3] Define `StorageLayout` struct in `crates/smartmuv-core/src/layout.rs`
- [x] T022 [US3] Create unit tests for layout serialization in `crates/smartmuv-core/tests/layout_test.rs`

## Phase 6: Key Source Analysis (User Story 4)
**Goal**: Implement structures for tracking mapping key origins.
**Priority**: P2

- [x] T023 [P] [US4] Define `EnvVar` and `EventLogRef` structs in `crates/smartmuv-core/src/analysis.rs`
- [x] T024 [US4] Define `KeySource` enum in `crates/smartmuv-core/src/analysis.rs`
- [x] T025 [US4] Create unit tests for key source serialization in `crates/smartmuv-core/tests/analysis_test.rs`

## Phase 7: Polish & Integration
**Goal**: Finalize the crate exports and ensure code quality.

- [x] T026 Export all public modules and types in `crates/smartmuv-core/src/lib.rs`
- [x] T027 Run `cargo clippy` and fix all warnings
- [x] T028 Verify all tests pass with `cargo test`
- [X] T029 Create integration tests for serialization [P]

## Dependencies
- US1 (Types) is a dependency for US2 (IR) and US3 (Layout).
- US2 (IR) and US3 (Layout) can be developed in parallel after US1.
- US4 (Analysis) is independent but logically follows the core structures.

## Implementation Strategy
- **MVP**: Complete Phase 1, 2, and 3 (Type System). This allows other modules to start working on parsing logic.
- **Incremental**: Add IR and Layout structures as the Parser and Layout Engine features are developed.
