# Data Model: Smartmuv Parser

## Core Entities

### 1. Parsing Context (Symbol Table)

The `ParsingContext` is responsible for resolving type names to their definitions.

```rust
pub struct ParsingContext {
    /// Global symbols (defined at file level)
    global_symbols: HashMap<String, Symbol>,
    /// Contract-level symbols (defined within the current contract)
    contract_symbols: HashMap<String, Symbol>,
}

#[derive(Clone, Debug)]
pub enum Symbol {
    Struct(smartmuv_core::types::Type),
    Enum(smartmuv_core::types::Type),
    Contract, // Treated as Address
}
```

### 2. Parser Error

Unified error type for the crate.

```rust
#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Solidity syntax error")]
    SyntaxError(Vec<solang_parser::diagnostics::Diagnostic>),
    #[error("Undefined type: {name}")]
    UndefinedType { name: String, location: SourceLocation },
    #[error("Recursion limit exceeded")]
    TypeRecursionLimitExceeded { max: usize },
    #[error("Unsupported feature: {feature}")]
    UnsupportedFeature { feature: String, location: SourceLocation },
}
```

## Mappings

### Solidity AST -> Core Type

| Solidity AST | Core Type | Notes |
| :--- | :--- | :--- |
| `Type::Uint(N)` | `PrimitiveKind::Uint` | `byte_size = N / 8` |
| `Type::Int(N)` | `PrimitiveKind::Int` | `byte_size = N / 8` |
| `Type::Address` | `PrimitiveKind::Address` | |
| `Type::Bool` | `PrimitiveKind::Bool` | |
| `Type::Bytes(N)` | `PrimitiveKind::Bytes` | Fixed size bytes |
| `Type::DynamicBytes` | `PrimitiveKind::Bytes` | Dynamic (handled as special case?) |
| `Type::String` | `PrimitiveKind::String` | |
| `VariableDeclaration` (Mapping) | `Type::Mapping` | Recursive conversion of key/value |
| `Type::Array` | `Type::Array` | Fixed or Dynamic |
| `Variable` (Identifier) | `Type::Struct` / `Enum` | Resolved via Symbol Table |

## Validation Rules

1.  **Recursion Depth**: Max 64 levels for nested types (arrays, mappings, structs).
2.  **Symbol Resolution**: All user-defined types must be resolvable in the current or global scope.
