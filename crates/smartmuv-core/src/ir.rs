use crate::types::{SourceLocation, Type};
use serde::{Deserialize, Serialize};

/// Represents a function definition in the Intermediate Representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionIR {
    /// The name of the function.
    pub name: String,
    /// The visibility (public, private, internal, external).
    pub visibility: String,
    /// The state mutability (pure, view, nonpayable, payable).
    pub state_mutability: String,
    /// The input parameters.
    pub inputs: Vec<Type>,
    /// The output parameters.
    pub outputs: Vec<Type>,
    /// The source location of the function definition.
    pub source_loc: SourceLocation,
}

/// Information about contract inheritance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InheritanceInfo {
    /// The names of direct base contracts.
    pub base_contracts: Vec<String>,
    /// The linearized inheritance order (C3 linearization).
    pub linearization: Vec<String>,
}

/// Represents a state variable definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateVariableIR {
    /// The name of the variable.
    pub name: String,
    /// The type of the variable.
    pub ty: Type,
    /// The name of the contract where this variable is defined.
    pub defined_in: String,
    /// Whether the variable is immutable.
    pub is_immutable: bool,
    /// Whether the variable is constant.
    pub is_constant: bool,
    /// The source location of the variable definition.
    pub source_loc: SourceLocation,
}

/// Represents a parsed contract in the Intermediate Representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractIR {
    /// The name of the contract.
    pub name: String,
    /// Inheritance information.
    pub inheritance: InheritanceInfo,
    /// The state variables defined in the contract.
    pub state_variables: Vec<StateVariableIR>,
    /// The functions defined in the contract.
    pub functions: Vec<FunctionIR>,
    /// The constructor definition, if present.
    pub constructor: Option<FunctionIR>,
}
