# Data Model: Advanced Parser

## Core IR Extensions (`smartmuv-core/src/ir.rs`)

### Statements
```rust
pub enum Statement {
    Block { statements: Vec<Statement>, loc: Loc },
    If { cond: Expression, then_branch: Box<Statement>, else_branch: Option<Box<Statement>>, loc: Loc },
    While { cond: Expression, body: Box<Statement>, loc: Loc },
    Return { expr: Option<Expression>, loc: Loc },
    Expression { expr: Expression, loc: Loc },
    VariableDefinition { decl: VariableDeclaration, value: Option<Expression>, loc: Loc },
    Assembly { block: YulBlock, loc: Loc }, // YulBlock is opaque AST
    Emit { event: Expression, loc: Loc },
    Revert { error: Expression, args: Vec<Expression>, loc: Loc },
    TryCatch { ... },
    // ... other statements
}
```

### Expressions
```rust
pub enum Expression {
    BoolLiteral(bool, Loc),
    NumberLiteral(u64, Loc), // Simplified for now, maybe BigInt later
    StringLiteral(String, Loc),
    Identifier(String, Loc),
    Binary { lhs: Box<Expression>, op: BinOp, rhs: Box<Expression>, loc: Loc },
    Unary { expr: Box<Expression>, op: UnaryOp, loc: Loc },
    FunctionCall { func: Box<Expression>, args: Vec<Expression>, loc: Loc },
    MemberAccess { expr: Box<Expression>, member: String, loc: Loc },
    IndexAccess { expr: Box<Expression>, index: Box<Expression>, loc: Loc },
    // ...
}
```

### Symbol Table (`smartmuv-core/src/analysis.rs`)

```rust
pub struct SymbolTable {
    pub scopes: Vec<Scope>,
    pub current_scope_index: usize,
}

pub struct Scope {
    pub symbols: HashMap<String, SymbolId>,
    pub parent_index: Option<usize>,
    pub kind: ScopeKind, // Global, Contract, Function, Block
}

pub enum Symbol {
    Variable(VariableSymbol),
    Function(FunctionSymbol),
    Struct(StructSymbol),
    Enum(EnumSymbol),
    Contract(ContractSymbol),
}
```

### Type System (`smartmuv-core/src/types.rs`)

```rust
pub enum Type {
    // ... existing basic types
    Struct(StructId),
    Enum(EnumId),
    Contract(ContractId),
    Array { inner: Box<Type>, size: Option<u64> },
    Mapping { key: Box<Type>, value: Box<Type> },
    UserDefined(String), // Unresolved type name
}
```

## Solana Annotations

```rust
pub struct SolanaAnnotation {
    pub payer: Option<String>,
    pub space: Option<u64>,
    pub seeds: Vec<String>,
    pub program_id: Option<String>,
}
```
