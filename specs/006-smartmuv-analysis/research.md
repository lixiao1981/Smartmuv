# Research: SmartMuv Analysis Module

**Feature**: `006-smartmuv-analysis`
**Status**: Complete

## 1. Unknowns & Clarifications

| Unknown | Resolution |
| :--- | :--- |
| **Sparse RDA Scope** | For v0.1, we will implement a basic "dense" RDA first. Sparse RDA (optimizing for VOI) will be a fast-follow optimization if performance benchmarks require it. The architecture will support it by allowing custom `RdaDomain` construction. |
| **Symbolic Execution** | Out of scope for v0.1. The module structure will include a `symbolic` module stub to reserve the namespace, but no implementation will be provided in this feature. |
| **EVM Integration** | Out of scope for v0.1. The analysis will focus purely on `ContractIR` (source-level). Bytecode analysis integration is deferred to v0.2. |
| **Parallelism Strategy** | We will use `rayon` for parallelizing `analyze_many`. It is the standard data-parallelism library in Rust and fits the "batch of independent contracts" model perfectly. |

## 2. Technology Choices

### Graph Library: `petgraph`
- **Decision**: Use `petgraph` for CFG representation.
- **Rationale**: Mature, widely used, supports standard graph algorithms (dominators, traversal) out of the box.
- **Alternatives**: Custom graph struct (too much maintenance), `graph-lib` (less mature).

### Bitset Library: `fixedbitset`
- **Decision**: Use `fixedbitset` for RDA bit vectors.
- **Rationale**: Efficient, compact, and specifically designed for dense bit sets where the size is known upfront (number of definitions).
- **Alternatives**: `bit-vec` (older), `roaring` (better for sparse, but RDA sets are often dense locally).

### Error Handling: `thiserror`
- **Decision**: Use `thiserror` for library errors.
- **Rationale**: Standard practice in Rust libraries for defining custom error enums without boilerplate.
- **Alternatives**: `anyhow` (better for apps/CLI, not libraries).

## 3. Architecture & Patterns

### Pipeline Design
- **Pattern**: Linear Pipeline (`IR -> CFG -> RDA -> Backtrace -> Result`)
- **Rationale**: Simplifies state management. Each stage produces an immutable artifact consumed by the next.

### Data Flow Analysis
- **Pattern**: Monotone Framework (Worklist Algorithm)
- **Rationale**: Standard algorithm for RDA. Guarantees termination for finite lattices (bitsets).

### Key Backtracking
- **Pattern**: Recursive Descent with Cycle Detection
- **Rationale**: Mapping keys are often derived from simple expressions. Full symbolic execution is overkill for v0.1. A depth-limited recursive search covers >90% of cases (e.g., `mapping[msg.sender]`).

## 4. Integration Strategy

- **SmartMuv Core**: We will strictly use types from `smartmuv-core` (`Type`, `StorageLayout`, `ContractIR`) to ensure interoperability.
- **SmartMuv Parser**: The analyzer will accept `ContractIR` produced by the parser. We assume the parser handles AST normalization.

## 5. Risks

- **Performance**: RDA can be slow ($O(N^2)$) on very large functions.
  - *Mitigation*: Implement timeouts (`function_timeout_ms`) and depth limits.
- **Recursion Depth**: Backtracking might stack overflow on deep dependency chains.
  - *Mitigation*: Use an explicit stack or strict recursion depth limit (`max_backtrack_depth`).
