use crate::types::{SourceLocation, Type};
use serde::{Deserialize, Serialize};

/// Solana-specific annotations extracted from doc comments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SolanaAnnotation {
    /// The account that pays for the storage (e.g., `@payer(user)`).
    pub payer: Option<String>,
    /// The space required for the account (e.g., `@space(100)`).
    pub space: Option<u64>,
    /// The seeds for PDA derivation (e.g., `@seed("my_seed")`).
    pub seeds: Vec<String>,
    /// The program ID (e.g., `@program_id("...")`).
    pub program_id: Option<String>,
}

/// Represents a function parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parameter {
    pub name: Option<String>,
    pub ty: Type,
    pub loc: SourceLocation,
}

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
    pub inputs: Vec<Parameter>,
    /// The output parameters.
    pub outputs: Vec<Parameter>,
    /// The body of the function.
    pub body: Option<Statement>,
    /// Solana-specific annotations.
    pub annotations: SolanaAnnotation,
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
    /// Solana-specific annotations.
    pub annotations: SolanaAnnotation,
    /// The source location of the variable definition.
    pub source_loc: SourceLocation,
}

/// Represents a parsed source unit containing multiple contracts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceUnit {
    pub contracts: Vec<ContractIR>,
    // TODO: Add file-level structs, enums, constants, functions
}

/// Represents a parsed contract in the Intermediate Representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractIR {
    /// The name of the contract.
    pub name: String,
    /// The inheritance information.
    pub inheritance: InheritanceInfo,
    /// The functions defined in the contract.
    pub functions: Vec<FunctionIR>,
    /// The state variables defined in the contract.
    pub state_variables: Vec<StateVariableIR>,
    /// The structs defined in the contract.
    pub structs: Vec<StructIR>,
    /// The enums defined in the contract.
    pub enums: Vec<EnumIR>,
    /// Solana-specific annotations.
    pub annotations: SolanaAnnotation,
    /// The source location of the contract definition.
    pub source_loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructIR {
    pub name: String,
    pub members: Vec<VariableDeclaration>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnumIR {
    pub name: String,
    pub variants: Vec<String>,
    pub loc: SourceLocation,
}

// --- Statements & Expressions ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Statement {
    Block {
        statements: Vec<Statement>,
        loc: SourceLocation,
    },
    If {
        cond: Expression,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
        loc: SourceLocation,
    },
    While {
        cond: Expression,
        body: Box<Statement>,
        loc: SourceLocation,
    },
    DoWhile {
        body: Box<Statement>,
        cond: Expression,
        loc: SourceLocation,
    },
    Return {
        expr: Option<Expression>,
        loc: SourceLocation,
    },
    Expression {
        expr: Expression,
        loc: SourceLocation,
    },
    VariableDefinition {
        decl: VariableDeclaration,
        value: Option<Expression>,
        loc: SourceLocation,
    },
    Assembly {
        block: YulBlock,
        loc: SourceLocation,
    },
    Emit {
        event: Expression,
        loc: SourceLocation,
    },
    Revert {
        error: Expression,
        args: Vec<Expression>,
        loc: SourceLocation,
    },
    Continue {
        loc: SourceLocation,
    },
    Break {
        loc: SourceLocation,
    },
    TryCatch {
        expr: Expression,
        returns: Option<(Vec<VariableDeclaration>, Box<Statement>)>,
        errors: Vec<(Option<String>, VariableDeclaration, Box<Statement>)>,
        loc: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariableDeclaration {
    pub ty: Option<Type>,
    pub name: Option<String>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YulBlock {
    // Opaque for now, just storing statements as generic YulStatement
    pub statements: Vec<YulStatement>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum YulStatement {
    // Simplified Yul representation
    Assignment {
        names: Vec<String>,
        value: YulExpression,
        loc: SourceLocation,
    },
    VariableDeclaration {
        names: Vec<String>,
        value: Option<YulExpression>,
        loc: SourceLocation,
    },
    Expression {
        expr: YulExpression,
        loc: SourceLocation,
    },
    Block {
        statements: Vec<YulStatement>,
        loc: SourceLocation,
    },
    If {
        cond: YulExpression,
        body: Box<YulStatement>,
        loc: SourceLocation,
    },
    Switch {
        cond: YulExpression,
        cases: Vec<YulSwitchCase>,
        default: Option<Box<YulStatement>>,
        loc: SourceLocation,
    },
    For {
        init: Box<YulStatement>,
        cond: YulExpression,
        post: Box<YulStatement>,
        body: Box<YulStatement>,
        loc: SourceLocation,
    },
    Leave {
        loc: SourceLocation,
    },
    Break {
        loc: SourceLocation,
    },
    Continue {
        loc: SourceLocation,
    },
    FunctionDefinition {
        name: String,
        params: Vec<String>,
        returns: Vec<String>,
        body: Box<YulStatement>,
        loc: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YulSwitchCase {
    pub value: YulExpression,
    pub body: Box<YulStatement>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum YulExpression {
    BoolLiteral(bool, SourceLocation),
    NumberLiteral(String, SourceLocation),
    StringLiteral(String, SourceLocation),
    Identifier(String, SourceLocation),
    FunctionCall {
        func: String,
        args: Vec<YulExpression>,
        loc: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Expression {
    BoolLiteral(bool, SourceLocation),
    NumberLiteral(String, SourceLocation), // Using String to handle large numbers/hex
    StringLiteral(String, SourceLocation),
    Identifier(String, SourceLocation),
    Binary {
        lhs: Box<Expression>,
        op: BinOp,
        rhs: Box<Expression>,
        loc: SourceLocation,
    },
    Unary {
        expr: Box<Expression>,
        op: UnaryOp,
        loc: SourceLocation,
    },
    FunctionCall {
        func: Box<Expression>,
        args: Vec<Expression>,
        loc: SourceLocation,
    },
    MemberAccess {
        expr: Box<Expression>,
        member: String,
        loc: SourceLocation,
    },
    IndexAccess {
        expr: Box<Expression>,
        index: Box<Expression>,
        loc: SourceLocation,
    },
    New {
        ty: Type,
        loc: SourceLocation,
    },
    Tuple {
        exprs: Vec<Option<Expression>>,
        loc: SourceLocation,
    },
    ArrayLiteral {
        exprs: Vec<Expression>,
        loc: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    And,
    Or,
    Xor,
    ShiftLeft,
    ShiftRight,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    More,
    MoreEqual,
    Assign,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnaryOp {
    Not,
    BitNot,
    Neg,
    Delete,
    IncrementPre,
    DecrementPre,
    IncrementPost,
    DecrementPost,
}
