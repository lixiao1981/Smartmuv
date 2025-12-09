# Public API Contract: smartmuv-parser

This document defines the public Rust API for the `smartmuv-parser` crate.

## `SourceParser`

The main entry point for parsing Solidity source code.

```rust
pub struct SourceParser;

impl SourceParser {
    /// Parses a Solidity source string into a list of ContractIRs.
    ///
    /// # Arguments
    ///
    /// * `src` - The Solidity source code as a string.
    ///
    /// # Returns
    ///
    /// * `Result<Vec<ContractIR>, ParserError>` - A list of parsed contracts or an error.
    pub fn parse_str(src: &str) -> Result<Vec<ContractIR>, ParserError>;
}
```

## `ParserError`

The error type returned by the parser.

```rust
pub enum ParserError {
    SyntaxError(Vec<solang_parser::diagnostics::Diagnostic>),
    UndefinedType { name: String, location: SourceLocation },
    TypeRecursionLimitExceeded { max: usize },
    UnsupportedFeature { feature: String, location: SourceLocation },
}
```

## Dependencies

- Input: `&str` (Source code)
- Output: `smartmuv_core::ir::ContractIR`
