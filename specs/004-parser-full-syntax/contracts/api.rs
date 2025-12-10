// This file represents the public API contract for the parser.

/// Main entry point for parsing a Solidity source file.
pub fn parse_source(src: &str) -> Result<SourceUnit, SmartmuvError>;

/// Performs semantic analysis on the parsed source unit.
/// Resolves types and links symbols.
/// Returns a list of errors instead of failing fast.
pub fn analyze(source_unit: &mut SourceUnit) -> AnalysisResult;

/// Result of the semantic analysis.
pub struct AnalysisResult {
    pub symbol_table: SymbolTable,
    pub errors: Vec<SmartmuvError>,
    pub warnings: Vec<SmartmuvError>,
}

/// Extended SourceUnit to include analysis data.
pub struct SourceUnit {
    pub contracts: Vec<ContractIR>,
    pub structs: Vec<StructIR>,
    pub enums: Vec<EnumIR>,
    // ...
}

/// Contract Internal Representation with full body support.
pub struct ContractIR {
    pub name: String,
    pub functions: Vec<FunctionIR>,
    pub state_variables: Vec<StateVariableIR>,
    pub annotations: SolanaAnnotation,
    // ...
}

pub struct FunctionIR {
    pub name: String,
    pub body: Option<BlockStatement>,
    pub visibility: Visibility,
    pub mutability: Mutability,
    pub params: Vec<Parameter>,
    pub returns: Vec<Parameter>,
    pub annotations: SolanaAnnotation,
}
