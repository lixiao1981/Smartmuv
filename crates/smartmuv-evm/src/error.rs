use thiserror::Error;

#[derive(Error, Debug)]
pub enum SmartmuvError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("EVM execution error: {0}")]
    EvmExecution(String),

    #[error("Packing error: {0}")]
    Packing(String),

    #[error("Collision detected at slot {0}")]
    Collision(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}
