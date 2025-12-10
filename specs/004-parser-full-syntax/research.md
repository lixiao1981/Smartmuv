# Research: Advanced Parser & Semantic Analysis

**Feature**: `004-parser-full-syntax`
**Status**: Completed

## Unknowns & Clarifications

### 1. Performance Goals
*   **Question**: What are the performance targets?
*   **Finding**: The Constitution states "Performance (性能兼顾)" is a core principle but secondary to correctness.
*   **Decision**: Aim for < 100ms parsing time for standard contracts (e.g., ERC20). No specific hard constraint yet.

### 2. Solang AST Mapping
*   **Question**: How to map `solang_parser::pt` nodes to `ContractIR`?
*   **Finding**: `solang-parser` provides a comprehensive Parse Tree (PT).
*   **Decision**:
    *   Create `Statement` and `Expression` enums in `smartmuv-core` that mirror the necessary structure for analysis.
    *   Do NOT wrap `solang_parser` types directly; convert them to our own IR to decouple from the parser dependency in the core.
    *   Use `converter.rs` in `smartmuv-parser` for the transformation.

### 3. Semantic Analysis Strategy
*   **Question**: How to handle forward references and type resolution?
*   **Finding**: Solidity allows using types before they are defined.
*   **Decision**: Implement a **Multi-Pass Analysis**:
    1.  **Discovery Pass**: Scan all files to collect Type Definitions (Structs, Enums, Contracts) into a Global Symbol Table.
    2.  **Resolution Pass**: Traverse the AST again to resolve variable declarations and function signatures against the Symbol Table.
    3.  **Body Analysis Pass**: Analyze function bodies, resolving variable references to their declarations (Local vs State vs Global).
*   **Clarification**: **Collect All Errors** strategy. The analyzer will accumulate errors in a list rather than returning `Err` immediately.

### 4. Solana Annotations
*   **Question**: How to extract `@payer` and `@space`?
*   **Finding**: Solang attaches doc comments to nodes.
*   **Decision**: Implement a `DocCommentParser` utility that scans the `doc` field of AST nodes. Use Regex to extract `@key(value)` patterns.

### 5. Yul Support
*   **Question**: How to handle `assembly` blocks?
*   **Finding**: `solang-parser` parses Yul into `pt::YulBlock`.
*   **Decision**: **Store AST Only**. Map `pt::YulBlock` to `Statement::Assembly(YulBlockIR)`. Do not perform semantic analysis (variable resolution) inside Yul blocks for this phase.

### 6. Import Handling
*   **Question**: Should we resolve imports?
*   **Decision**: **Single File Only**. The parser will process the given source string. `import` statements will be parsed into the IR but not followed/resolved from disk.

## Technology Choices

*   **Parser**: `solang-parser` (Existing)
*   **IR Storage**: Rust `enum` and `struct` (Safe, Typed)
*   **Symbol Table**: `HashMap<String, SymbolId>` with Scope Stack.
*   **Error Handling**: `SmartmuvError` with `SourceLocation`.

## Alternatives Considered

*   **Using `syn-solidity`**: Rejected. `solang-parser` is more mature and used by Solang compiler.
*   **Direct AST Analysis**: Rejected. Converting to our own IR allows us to normalize data and add analysis-specific metadata (like resolved types) that the raw Parse Tree lacks.
