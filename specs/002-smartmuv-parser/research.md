# Research: Smartmuv Parser

**Feature**: Smartmuv Parser Implementation
**Status**: Complete

## Unknowns & Resolutions

### 1. Solang Parser AST Structure for Complex Types
**Question**: How does `solang-parser` represent complex nested types like `mapping(address => mapping(uint => MyStruct))`?
**Resolution**: `solang-parser` uses a recursive `Expression` enum. `Type::Mapping` contains key and value types, which can themselves be `Type::Mapping` or `Type::UserDefined`.
**Decision**: We will use a recursive `TypeMapper` that handles `Expression::Type`, `Expression::VariableDeclaration` (for mappings), and `Expression::Variable` (for user-defined types). We need to handle the `Box`ed types in `solang-parser`'s AST.

### 2. Error Handling Strategy
**Question**: How to map `solang-parser` diagnostics to `ParserError`?
**Resolution**: `solang-parser` returns a list of `Diagnostic` structs.
**Decision**: We will wrap these in `ParserError::SyntaxError(Vec<Diagnostic>)`. For our own errors (undefined types, recursion limit), we will use specific variants in `ParserError`.

### 3. Symbol Table Scope
**Question**: Do we need to handle block-level scoping (e.g., structs defined inside functions)?
**Resolution**: Solidity allows structs/enums inside contracts and files, but rarely inside functions (though possible in newer versions).
**Decision**: We will implement a `ScopedSymbolTable` that supports Global and Contract scopes. Function-local type definitions (if any) will be handled by the function scope, but for `ContractIR` generation (state variables), we mostly care about Contract and Global scopes.

## Technology Choices

- **Parser Library**: `solang-parser` (Standard choice for Rust-based Solidity tooling).
- **Error Library**: `thiserror` (Standard for libraries).
- **Logging**: `tracing` (Standard for structured logging).

## Best Practices

- **Recursion Limit**: Enforce a depth limit (e.g., 64) during type conversion to prevent stack overflow.
- **Two-Pass Parsing**: Essential for handling forward references in Solidity.
- **No Panic**: Use `Result` for all fallible operations.
