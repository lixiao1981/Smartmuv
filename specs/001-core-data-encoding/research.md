# Research: Core Data Structures

**Feature**: `001-core-data-encoding`
**Date**: 2025-12-09

## Decisions & Rationale

### 1. 256-bit Integer Representation
- **Decision**: Use `alloy_primitives::U256`.
- **Rationale**: `alloy_primitives` is the modern standard for Ethereum development in Rust, offering high performance and broad ecosystem compatibility. It supersedes `primitive_types`.
- **Alternatives Considered**:
    - `primitive_types::U256`: Older standard, widely used but being phased out in favor of Alloy.
    - `ethnum`: Lightweight but less integrated with the broader Ethereum Rust ecosystem.

### 2. Recursive Type Handling
- **Decision**: Use `Box<T>` for recursive variants in the `Type` enum (e.g., `Array(Box<ArrayType>)`, `Mapping(Box<MappingType>)`).
- **Rationale**: Rust requires types to have a known size at compile time. Recursive types have infinite size without indirection. `Box<T>` provides heap allocation to solve this.
- **Alternatives Considered**:
    - `Rc<T>` / `Arc<T>`: Adds reference counting overhead which is unnecessary for a purely tree-like type structure where ownership is clear.
    - Disallowing recursion: severely limits Solidity compatibility.

### 3. Stack Overflow Prevention
- **Decision**: Enforce a hard nesting depth limit (e.g., 64) during parsing/construction.
- **Rationale**: Deeply nested structures can cause stack overflows during recursive serialization/deserialization or traversal. A hard limit is a simple and effective defense.
- **Alternatives Considered**:
    - Iterative traversal: More complex to implement for all operations (serialization, visiting).
    - Stacker: A library to grow the stack, but adds complexity and dependency.

### 4. Unknown Type Handling
- **Decision**: Strict failure with `SmartmuvError::UnsupportedType`.
- **Rationale**: Downstream modules (Layout, Extraction) rely on precise type information. A placeholder "Unknown" type would propagate errors to runtime or result in incorrect data extraction.
- **Alternatives Considered**:
    - `Type::Unknown(String)`: Allows parsing to continue but defers the error, potentially causing confusing failures later.

## Dependencies

- `serde`: For serialization/deserialization (Standard).
- `alloy_primitives`: For EVM primitives.
- `thiserror`: For ergonomic error definition.
