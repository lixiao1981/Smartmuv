# API Contract: SmartMuv Analysis

**Language**: Rust
**Crate**: `smartmuv-analysis`

## Public Interface

```rust
/// Configuration for the analysis engine
pub struct AnalyzerConfig {
    pub parallel: bool,
    pub enable_interproc: bool,
    pub rda_sparse: bool,
    pub function_timeout_ms: u64,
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

/// Main entry point for analysis
pub struct Analyzer {
    config: AnalyzerConfig,
}

impl Analyzer {
    /// Create a new analyzer with the given configuration
    pub fn new(config: AnalyzerConfig) -> Self;

    /// Analyze a single contract
    pub fn analyze_contract(
        &self,
        contract: &smartmuv_core::ir::ContractIR,
        layout: &smartmuv_core::layout::StorageLayout,
    ) -> Result<AnalysisResult, smartmuv_core::error::SmartmuvError>;

    /// Analyze multiple contracts in parallel (if configured)
    pub fn analyze_many<I>(
        &self,
        inputs: I,
    ) -> Vec<Result<AnalysisResult, smartmuv_core::error::SmartmuvError>>
    where
        I: IntoIterator<Item = (smartmuv_core::ir::ContractIR, smartmuv_core::layout::StorageLayout)>;
}

/// Result of the analysis
pub struct AnalysisResult {
    pub contract_address: Option<alloy_primitives::Address>,
    pub contract_name: Option<String>,
    pub mappings: Vec<MappingInfo>,
    pub function_errors: Vec<FunctionError>,
}

pub struct FunctionError {
    pub function_name: String,
    pub error: String,
}

impl AnalysisResult {
    /// Helper to find keys for a specific mapping by name
    pub fn keys_for_mapping(&self, name: &str) -> Option<&[KeyInfo]>;
}
```
