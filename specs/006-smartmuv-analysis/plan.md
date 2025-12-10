# Implementation Plan: SmartMuv Analysis Module

**Branch**: `006-smartmuv-analysis` | **Date**: 2025-12-10 | **Spec**: [specs/006-smartmuv-analysis/spec.md](../spec.md)
**Input**: Feature specification from `/specs/006-smartmuv-analysis/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement the `smartmuv-analysis` crate to provide static analysis capabilities for smart contracts. This includes constructing Control Flow Graphs (CFG), performing Reaching Definitions Analysis (RDA), and backtracking data flow to identify mapping key sources. The module will serve as the core analysis engine for the SmartMuv system, enabling downstream security checks and data extraction.

## Technical Context

**Language/Version**: Rust 1.91.1+
**Primary Dependencies**: `petgraph` (CFG), `fixedbitset` (RDA), `smartmuv-core` (Types), `smartmuv-parser` (IR)
**Storage**: N/A (In-memory analysis)
**Testing**: `cargo test` (Unit & Integration)
**Target Platform**: Linux server / CLI
**Project Type**: Rust Crate (Library)
**Performance Goals**: <100ms per standard contract analysis
**Constraints**: No `unwrap`/`expect`, checked arithmetic, memory safety
**Scale/Scope**: Capable of batch processing thousands of contracts

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- [x] **Safety First**: All arithmetic operations will use checked/saturating methods.
- [x] **Correctness Priority**: Analysis will be conservative (over-approximation) to avoid false negatives.
- [x] **Clarity & Readability**: Code will be documented with rustdoc; complex algorithms (RDA, Backtracking) will have explanatory comments.
- [x] **Performance**: Hot paths (CFG traversal, bitset operations) will be optimized and benchmarked.
- [x] **Toolchain**: Rust 1.91.1+ will be used.
- [x] **Error Handling**: `thiserror` will be used for `AnalysisError`; no panics allowed.

## Project Structure

### Documentation (this feature)

```text
specs/006-smartmuv-analysis/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output (API definitions)
└── tasks.md             # Phase 2 output
```

### Source Code (repository root)

```text
crates/smartmuv-analysis/
├── Cargo.toml
├── src/
│   ├── lib.rs           # Crate root
│   ├── engine.rs        # Analyzer & Pipeline
│   ├── cfg.rs           # Control Flow Graph
│   ├── rda.rs           # Reaching Definitions
│   ├── backtrace.rs     # Key Backtracking
│   ├── interproc.rs     # Inter-procedural analysis (stub/basic)
│   ├── symbolic.rs      # Symbolic execution (stub/optional)
│   └── errors.rs        # Error types
└── tests/
    ├── cfg_test.rs
    ├── rda_test.rs
    └── backtrace_test.rs
```

**Structure Decision**: New crate `smartmuv-analysis` within the existing Cargo workspace.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

N/A - No violations anticipated.
