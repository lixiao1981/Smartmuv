# Implementation Plan: SmartMuv-EVM Storage Optimization

**Branch**: `005-evm-storage-opt` | **Date**: 2025-12-10 | **Spec**: [specs/005-evm-storage-opt/spec.md](../spec.md)
**Input**: Feature specification from `/specs/005-evm-storage-opt/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement a storage optimization toolchain for EVM smart contracts consisting of two main components:
1. **StorageSniffer**: A `revm` Inspector that traces storage access patterns (SLOAD/SSTORE) during transaction execution to identify hot/cold slots.
2. **StaticSlotPacker**: An optimization engine that uses the trace data to generate a gas-optimized storage layout using a weighted bin packing algorithm.

## Technical Context

**Language/Version**: Rust 1.91.1+
**Primary Dependencies**: 
- `revm` (for EVM execution and inspection)
- `alloy-primitives` (for EVM types and bitwise operations)
- `serde` (for JSON input/output)
- `thiserror` (for error handling)
**Storage**: File-based (JSON reports for analysis and layout)
**Testing**: `cargo test` (Unit tests for packer, Integration tests for sniffer using `revm`)
**Target Platform**: Linux (CLI tool)
**Project Type**: Rust Workspace (New Crate `smartmuv-evm`)
**Performance Goals**: 
- Analysis overhead < 20%
- Optimization < 1s for 500 variables
**Constraints**: 
- Must use checked/saturating arithmetic (Safety First)
- No `unwrap`/`expect` in library code
- Strict type safety for EVM primitives
**Scale/Scope**: Supports standard Solidity storage layout rules

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- [x] **Safety First**: Slot packing logic must ensure no data overlap. Arithmetic must be checked.
- [x] **Correctness Priority**: The generated layout must be semantically equivalent to the source intent (minus ordering).
- [x] **Clarity & Readability**: Complex packing algorithms must be well-documented.
- [x] **Performance**: `revm` integration should be efficient.
- [x] **Standards**: Will use `thiserror`, `tracing`, and follow workspace structure.

## Project Structure

### Documentation (this feature)

```text
specs/005-evm-storage-opt/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output (JSON schemas)
└── tasks.md             # Phase 2 output
```

### Source Code (repository root)

```text
crates/
├── smartmuv-evm/          # NEW CRATE
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── error.rs       # SmartmuvError definition
│   │   ├── types.rs       # SlotTrace, OptimizationTarget, etc.
│   │   ├── sniffer.rs     # StorageSniffer (revm Inspector)
│   │   ├── packer.rs      # StaticSlotPacker (Bin Packing Algo)
│   │   └── utils.rs
│   └── tests/
│       ├── sniffer_test.rs
│       └── packer_test.rs
```

**Structure Decision**: Create a new crate `smartmuv-evm` to encapsulate the heavy `revm` dependency and EVM-specific logic, keeping `smartmuv-core` lightweight.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

N/A

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
