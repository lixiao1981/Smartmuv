# Smartmuv Development Guidelines

Auto-generated from all feature plans. Last updated: 2025-12-09

## Active Technologies
- Rust 1.75+ + `serde`, `alloy_primitives`, `thiserror` (001-core-data-encoding)
- N/A (In-memory data structures) (001-core-data-encoding)
- Rust 1.91.1+ + `solang-parser` (upstream), `smartmuv-core` (internal) (004-parser-full-syntax)
- N/A (In-memory) (004-parser-full-syntax)
- File-based (JSON reports for analysis and layout) (005-evm-storage-opt)
- Rust 1.91.1+ + `petgraph` (CFG), `fixedbitset` (RDA), `smartmuv-core` (Types), `smartmuv-parser` (IR), `smartmuv-evm` (Bytecode utils) (006-smartmuv-analysis)
- N/A (In-memory analysis) (006-smartmuv-analysis)

- (001-core-data-encoding)

## Project Structure

```text
backend/
frontend/
tests/
```

## Commands

# Add commands for 

## Code Style

: Follow standard conventions

## Recent Changes
- 006-smartmuv-analysis: Added Rust 1.91.1+ + `petgraph` (CFG), `fixedbitset` (RDA), `smartmuv-core` (Types), `smartmuv-parser` (IR), `smartmuv-evm` (Bytecode utils)
- 006-smartmuv-analysis: Added [if applicable, e.g., PostgreSQL, CoreData, files or N/A]
- 006-smartmuv-analysis: Added Rust 1.91.1+ + `petgraph` (CFG), `fixedbitset` (RDA), `smartmuv-core` (Types), `smartmuv-parser` (IR), `smartmuv-evm` (Bytecode utils)


<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
