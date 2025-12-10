# Tasks: SmartMuv Analysis Module

**Feature**: `006-smartmuv-analysis`
**Status**: Pending
**Spec**: [specs/006-smartmuv-analysis/spec.md](spec.md)

## Phase 1: Setup
*Goal: Initialize the crate structure and define core types.*

- [x] T001 Create `smartmuv-analysis` crate in `crates/smartmuv-analysis` with dependencies (`petgraph`, `fixedbitset`, `rayon`, `thiserror`, `smartmuv-core`)
- [x] T002 Define `AnalysisError` and `FunctionError` types in `crates/smartmuv-analysis/src/errors.rs`
- [x] T003 Define `AnalyzerConfig`, `AnalysisResult`, and `MappingInfo` structs in `crates/smartmuv-analysis/src/lib.rs` (exposing public API)
- [x] T004 Create module stubs (`engine.rs`, `cfg.rs`, `rda.rs`, `backtrace.rs`, `interproc.rs`, `symbolic.rs`) in `crates/smartmuv-analysis/src/lib.rs`

## Phase 2: Foundational
*Goal: Implement the core graph algorithms (CFG & RDA) required for any analysis.*

- [x] T005 [P] Define `BasicBlock`, `Instruction` wrapper, and `ControlFlowGraph` types in `crates/smartmuv-analysis/src/cfg.rs`
- [x] T006 Implement CFG construction logic (converting `ContractIR` to `petgraph::Graph`) in `crates/smartmuv-analysis/src/cfg.rs`
- [x] T007 [P] Define `Definition`, `DefinitionKind` and `RdaState` types in `crates/smartmuv-analysis/src/rda.rs`
- [x] T008 Implement Reaching Definitions Analysis (worklist algorithm) using `fixedbitset` in `crates/smartmuv-analysis/src/rda.rs`
- [x] T009 Create unit tests for CFG construction with simple control flows in `crates/smartmuv-analysis/tests/cfg_test.rs`
- [x] T010 Create unit tests for RDA with known definition sets in `crates/smartmuv-analysis/tests/rda_test.rs`

## Phase 3: User Story 1 - Core Contract Analysis
*Goal: Analyze a single contract to identify mappings and storage writes.*

- [x] T011 [US1] Implement `Analyzer` struct and `new` method in `crates/smartmuv-analysis/src/engine.rs`
- [x] T011a [US1] Implement input validation to reject malformed `ContractIR` in `crates/smartmuv-analysis/src/engine.rs`
- [x] T012 [US1] Implement `analyze_contract` skeleton that orchestrates CFG construction in `crates/smartmuv-analysis/src/engine.rs`
- [x] T013 [US1] Implement logic to scan CFG blocks for `SSTORE` operations targeting mappings in `crates/smartmuv-analysis/src/engine.rs`
- [x] T014 [US1] Populate `AnalysisResult` with detected `MappingInfo` (leaving keys empty for now) in `crates/smartmuv-analysis/src/engine.rs`
- [x] T015 [US1] Create integration test for basic mapping detection in `crates/smartmuv-analysis/tests/analysis_test.rs`

## Phase 4: User Story 3 - Key Backtracking
*Goal: Trace data flow to determine the source of mapping keys.*

- [x] T016 [P] [US3] Define `KeySource`, `KeyApproximation`, and `AccessPattern` types in `crates/smartmuv-analysis/src/backtrace.rs`
- [x] T017 [US3] Implement `Backtracker` struct with depth-limited recursive search in `crates/smartmuv-analysis/src/backtrace.rs`
- [x] T018 [US3] Implement backtracking logic for `TransactionSender` (`msg.sender`) and `Constant` sources in `crates/smartmuv-analysis/src/backtrace.rs`
- [x] T019 [US3] Implement backtracking logic for `FunctionParameter` sources in `crates/smartmuv-analysis/src/backtrace.rs`
- [x] T020 [US3] Implement backtracking logic for `FromStorage` (`SLOAD`) sources in `crates/smartmuv-analysis/src/backtrace.rs`
- [x] T021 [US3] Implement handling for `Phi` nodes (branch merging) in backtracking in `crates/smartmuv-analysis/src/backtrace.rs`
- [x] T022 [US3] Integrate `Backtracker` into `Analyzer::analyze_contract` to populate `keys` in `MappingInfo` in `crates/smartmuv-analysis/src/engine.rs`
- [x] T023 [US3] Create tests for key backtracking scenarios (sender, param, storage) in `crates/smartmuv-analysis/tests/backtrace_test.rs`

## Phase 5: User Story 2 - Batch Analysis
*Goal: Enable parallel processing of multiple contracts with timeouts.*

- [x] T024 [US2] Implement `analyze_many` using `rayon` for parallel iteration in `crates/smartmuv-analysis/src/engine.rs`
- [x] T025 [US2] Implement `function_timeout_ms` enforcement using `std::time::Instant` checks in `crates/smartmuv-analysis/src/engine.rs`
- [x] T026 [US2] Implement error collection for partial failures (FunctionError) in `crates/smartmuv-analysis/src/engine.rs`
- [x] T027 [US2] Verify order preservation in batch analysis results in `crates/smartmuv-analysis/tests/batch_test.rs`

## Phase 6: Polish & Cross-Cutting
*Goal: Finalize the module with stubs, optimizations, and documentation.*

- [x] T028 Add stubs for `interproc.rs` and `symbolic.rs` (future features) in `crates/smartmuv-analysis/src/`
- [x] T029 [Optional] Implement Sparse RDA optimization if benchmarks indicate performance issues in `crates/smartmuv-analysis/src/rda.rs`
- [x] T030 Add benchmarks for CFG construction and RDA in `crates/smartmuv-analysis/benches/analysis_benchmark.rs`
- [x] T031 Finalize rustdoc documentation for public API in `crates/smartmuv-analysis/src/lib.rs`

## Dependencies

- **Phase 2** depends on **Phase 1**
- **Phase 3** depends on **Phase 2** (needs CFG/RDA)
- **Phase 4** depends on **Phase 3** (needs mapping detection points)
- **Phase 5** depends on **Phase 3** (needs basic analysis logic)
- **Phase 6** depends on **Phase 4 & 5**

## Parallel Execution Examples

- **Phase 2**: T005 (CFG types) and T007 (RDA types) can be implemented in parallel.
- **Phase 4**: T016 (Types) is independent. T018, T019, T020 (Source handlers) can be implemented in parallel once T017 (Backtracker shell) is ready.

## Implementation Strategy

1.  **MVP (Phases 1-3)**: Get the analyzer running for single contracts, identifying mappings without key sources. This validates the CFG/RDA pipeline.
2.  **Data Flow (Phase 4)**: Add the "brain" to the analyzer to understand key sources. This is the high-value security feature.
3.  **Scale (Phase 5)**: Enable batch processing for production use.
