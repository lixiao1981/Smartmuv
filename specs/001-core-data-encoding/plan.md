# Implementation Plan: Core Data Structures

**Branch**: `001-core-data-encoding` | **Date**: 2025-12-09 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-core-data-encoding/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

This feature implements the foundational data structures for the Smartmuv system, including the Solidity Type system, Contract Intermediate Representation (IR), Storage Layout, and Key Source analysis structures. These structures serve as the common language between the parser, layout engine, and extraction modules.

## Technical Context

**Language/Version**: Rust 1.91.1+
**Primary Dependencies**: `serde`, `alloy_primitives`, `thiserror`
**Storage**: N/A (In-memory data structures)
**Testing**: `cargo test`
**Target Platform**: Linux / Cross-platform
**Project Type**: Rust Library (`crates/smartmuv-core`)
**Performance Goals**: Efficient serialization/deserialization for large contracts.
**Constraints**: Must handle recursive types safely (depth limit).
**Scale/Scope**: Core library used by all other modules.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- [x] Library-First: Implemented as a standalone crate `smartmuv-core`.
- [x] Test-First: Unit tests will be written for serialization and type properties.
- [x] Simplicity: Using standard `serde` and `alloy_primitives`.

## Project Structure

### Documentation (this feature)

```text
specs/001-core-data-encoding/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
crates/smartmuv-core/
├── Cargo.toml
├── src/
│   ├── lib.rs           # Crate root, exports modules
│   ├── types.rs         # Type system (Type, ElementaryType, etc.)
│   ├── ir.rs            # Contract IR (ContractIR, StateVariableIR)
│   ├── layout.rs        # Storage Layout (StorageLayout, StorageLocation)
│   ├── analysis.rs      # Analysis structures (KeySource)
│   └── error.rs         # SmartmuvError
└── tests/
    ├── types_test.rs
    ├── layout_test.rs
    └── serialization_test.rs
```

**Structure Decision**: Standard Rust library structure with modules for each major domain (types, ir, layout, analysis).

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

N/A
