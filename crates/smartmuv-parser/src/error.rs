use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Syntax error: {0}")]
    SyntaxError(String),

    #[error("Undefined type: {0}")]
    UndefinedType(String),

    #[error("Recursion limit exceeded: {0}")]
    RecursionLimitExceeded(String),

    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),

    #[error("Import error: {0}")]
    ImportError(String),

    #[error("Unknown error")]
    Unknown,
}
