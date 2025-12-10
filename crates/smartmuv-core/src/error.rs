use thiserror::Error;

/// Errors that can occur within the Smartmuv core library.
#[derive(Error, Debug)]
pub enum SmartmuvError {
    /// The Solidity type is not supported by this version of Smartmuv.
    #[error("Unsupported type: {0}")]
    UnsupportedType(String),
    /// The type recursion depth exceeded the configured limit.
    #[error("Recursion depth exceeded: {0}")]
    RecursionDepthExceeded(String),
    /// An error occurred during serialization or deserialization.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    /// An I/O error occurred.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    /// A symbol resolution error occurred.
    #[error("Resolution error: {0}")]
    ResolutionError(String),
}

/// A specialized `Result` type for Smartmuv operations.
pub type Result<T> = std::result::Result<T, SmartmuvError>;
