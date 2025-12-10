# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [link]
**Input**: Feature specification from `/specs/[###-feature-name]/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement full Solidity syntax parsing (function bodies, expressions), multi-pass semantic analysis (symbol resolution, type checking), and Yul assembly support. This extends the MVP parser to enable deep behavioral analysis of contracts.

## Technical Context

**Language/Version**: Rust 1.91.1+ (Edition 2021)
**Primary Dependencies**: `solang-parser` (upstream), `smartmuv-core` (internal IR)
**Storage**: N/A (In-memory analysis)
**Testing**: `cargo test` (Unit), `cargo test --test integration` (Integration)
**Target Platform**: Linux / macOS / Windows (CLI & Library)
**Project Type**: Rust Cargo Workspace
**Performance Goals**: < 100ms parsing time for standard contracts
**Constraints**: Single-file analysis only (no disk I/O for imports), "Collect All Errors" strategy
**Scale/Scope**: Full Solidity syntax coverage (Statements, Expressions, Yul)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Safety First**: Checked arithmetic used in IR; no `unsafe` blocks planned.
- **Correctness Priority**: Multi-pass analysis ensures accurate symbol resolution.
- **Clarity**: Code structured into distinct phases (Discovery, Resolution, Body).
- **Performance**: Single-pass parsing with efficient IR conversion.

## Project Structure

### Documentation (this feature)

```text
specs/004-parser-full-syntax/
├── plan.md              # This file
├── research.md          # Technical decisions & trade-offs
├── data-model.md        # IR & Type System definitions
├── quickstart.md        # Usage examples
├── contracts/           # API definitions (api.rs)
└── tasks.md             # Implementation tasks
```

### Source Code (repository root)

```text
crates/
├── smartmuv-core/       # Shared IR, Types, Errors
│   ├── src/
│   │   ├── ir.rs        # Statement/Expression enums
│   │   ├── types.rs     # Type system extensions
│   │   └── analysis.rs  # Symbol Table definitions
├── smartmuv-parser/     # Parsing & Analysis Logic
│   ├── src/
│   │   ├── lib.rs       # Lib entry point
│   │   ├── converter.rs # PT -> IR conversion
│   │   ├── analyzer.rs  # Semantic Analysis passes
│   │   └── comments.rs  # Doc comment parsing
│   └── tests/           # Unit tests
```
**Structure Decision**: Standard Rust Workspace layout with `smartmuv-core` (shared types) and `smartmuv-parser` (logic).

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| None | N/A | N/A |
