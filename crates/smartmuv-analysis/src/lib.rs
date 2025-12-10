//! # SmartMuv Analysis
//!
//! This crate provides the static analysis engine for SmartMuv.
//! It performs Control Flow Graph (CFG) construction, Reaching Definitions Analysis (RDA),
//! and data flow backtracking to identify storage access patterns and mapping keys.
//!
//! ## Key Components
//!
//! - [`Analyzer`]: The main entry point for running analysis on contracts.
//! - [`AnalyzerConfig`]: Configuration options for the analysis engine.
//! - [`AnalysisResult`]: The output of the analysis, containing detected mappings and keys.

pub mod backtrace;
pub mod cfg;
pub mod engine;
pub mod errors;
pub mod interproc;
pub mod rda;
pub mod symbolic;

use alloy_primitives::{Address, U256};
use serde::{Deserialize, Serialize};
use smartmuv_core::types::Type;

pub use backtrace::{AccessPattern, KeyApproximation, KeyInfo, KeySource};
pub use engine::Analyzer;
pub use errors::{AnalysisError, FunctionError};

/// Configuration for the analysis engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzerConfig {
    /// Enable parallel processing of contracts.
    pub parallel: bool,
    /// Enable inter-procedural analysis (future feature).
    pub enable_interproc: bool,
    /// Use sparse RDA representation (optimization).
    pub rda_sparse: bool,
    /// Timeout for analyzing a single function (in milliseconds).
    pub function_timeout_ms: u64,
    /// Maximum depth for backtracking data flow.
    pub max_backtrack_depth: usize,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            parallel: true,
            enable_interproc: false,
            rda_sparse: false,
            function_timeout_ms: 5000,
            max_backtrack_depth: 10,
        }
    }
}

/// Information about a detected storage mapping.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappingInfo {
    /// The name of the mapping variable.
    pub name: String,
    /// The storage slot of the mapping.
    pub slot: U256,
    /// The type of the mapping key.
    pub key_type: Type,
    /// The type of the mapping value.
    pub value_type: Type,
    /// Detected keys used to access this mapping.
    pub keys: Vec<KeyInfo>,
}

/// The result of analyzing a contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    /// The address of the contract (if known).
    pub contract_address: Option<Address>,
    /// The name of the contract.
    pub contract_name: Option<String>,
    /// List of detected mappings and their access patterns.
    pub mappings: Vec<MappingInfo>,
    /// Errors encountered during function analysis.
    pub function_errors: Vec<FunctionError>,
}

impl AnalysisResult {
    pub fn keys_for_mapping(&self, name: &str) -> Option<&[KeyInfo]> {
        self.mappings
            .iter()
            .find(|m| m.name == name)
            .map(|m| m.keys.as_slice())
    }
}
