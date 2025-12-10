use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AnalysisError {
    #[error("Analysis timeout")]
    Timeout,
    #[error("Backtracking depth exceeded")]
    DepthExceeded,
    #[error("Invalid IR: {0}")]
    InvalidIR(String),
    #[error("Core error: {0}")]
    Core(#[from] smartmuv_core::error::SmartmuvError),
}

/// Details about a failure in analyzing a specific function.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionError {
    pub function_name: String,
    pub error: String,
}
