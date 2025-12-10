//! Smartmuv Parser Crate
//!
//! This crate provides functionality to parse Solidity source code into Smartmuv's
//! Intermediate Representation (ContractIR). It handles type resolution,
//! import resolution, and error reporting.

pub mod analyzer;
pub mod comments;
pub mod context;
pub mod converter;
pub mod error;
pub mod mapper;
pub mod utils;

pub use converter::SourceParser;
pub use error::ParserError;

/// Trait for resolving imports in Solidity files.
pub trait ImportResolver {
    /// Resolves the content of an imported file given its path.
    fn resolve(&self, path: &str) -> Result<String, ParserError>;
}

/// Configuration for the parser.
pub struct ParserConfig {
    /// Maximum recursion depth for type resolution to prevent stack overflows.
    pub recursion_limit: usize,
    /// The resolver to use for handling imports.
    pub import_resolver: Box<dyn ImportResolver>,
}
