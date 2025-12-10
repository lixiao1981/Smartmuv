use smartmuv_core::analysis::{
    ContractSymbol, EnumSymbol, FunctionSymbol, Scope, ScopeKind, StructSymbol, Symbol, SymbolId,
    SymbolTable, VariableSymbol,
};
use smartmuv_core::error::SmartmuvError;
use smartmuv_core::ir::{Expression, SourceUnit, Statement};
use smartmuv_core::types::Type;
use std::collections::HashMap;

pub struct AnalysisResult {
    pub symbol_table: SymbolTable,
    pub errors: Vec<SmartmuvError>,
    pub warnings: Vec<SmartmuvError>,
}

pub struct Analyzer {
    symbol_table: SymbolTable,
    errors: Vec<SmartmuvError>,
    warnings: Vec<SmartmuvError>,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            symbol_table: SymbolTable::default(),
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    pub fn analyze(mut self, source_unit: &mut SourceUnit) -> AnalysisResult {
        // Pass 1: Discovery
        self.discover_types(source_unit);

        // Pass 2: Resolution
        self.resolve_signatures(source_unit);

        // Pass 3: Body Analysis
        self.analyze_bodies(source_unit);

        AnalysisResult {
            symbol_table: self.symbol_table,
            errors: self.errors,
            warnings: self.warnings,
        }
    }

    fn discover_types(&mut self, source_unit: &SourceUnit) {
        for contract in &source_unit.contracts {
            // Add contract symbol to global scope (0)
            let contract_symbol = Symbol::Contract(ContractSymbol {
                name: contract.name.clone(),
                loc: contract.source_loc.clone(),
            });
            self.add_symbol_to_scope(0, contract.name.clone(), contract_symbol);

            // Create scope for contract
            let contract_scope_index =
                self.create_scope(Some(0), ScopeKind::Contract(contract.name.clone()));

            // Add structs
            for s in &contract.structs {
                let symbol = Symbol::Struct(StructSymbol {
                    name: s.name.clone(),
                    loc: s.loc.clone(),
                });
                self.add_symbol_to_scope(contract_scope_index, s.name.clone(), symbol);
            }

            // Add enums
            for e in &contract.enums {
                let symbol = Symbol::Enum(EnumSymbol {
                    name: e.name.clone(),
                    loc: e.loc.clone(),
                });
                self.add_symbol_to_scope(contract_scope_index, e.name.clone(), symbol);
            }

            // Add state variables
            for v in &contract.state_variables {
                let symbol = Symbol::Variable(VariableSymbol {
                    name: v.name.clone(),
                    ty: v.ty.clone(),
                    loc: v.source_loc.clone(),
                });
                self.add_symbol_to_scope(contract_scope_index, v.name.clone(), symbol);
            }

            // Add functions
            for f in &contract.functions {
                let symbol = Symbol::Function(FunctionSymbol {
                    name: f.name.clone(),
                    params: f.inputs.iter().map(|p| p.ty.clone()).collect(),
                    returns: f.outputs.iter().map(|p| p.ty.clone()).collect(),
                    loc: f.source_loc.clone(),
                });
                self.add_symbol_to_scope(contract_scope_index, f.name.clone(), symbol);
            }
        }
    }

    fn resolve_signatures(&mut self, source_unit: &mut SourceUnit) {
        // Pass 2: Resolution
        // Re-traverse contracts to match scopes created in Pass 1
        let mut scope_index = 1; // 0 is global

        for contract in &mut source_unit.contracts {
            let contract_scope = scope_index;
            scope_index += 1; // Move past contract scope

            // Resolve state variable types
            for v in &contract.state_variables {
                if let Err(e) = self.resolve_type(contract_scope, &v.ty) {
                    self.errors.push(SmartmuvError::ResolutionError(format!(
                        "In variable '{}': {}",
                        v.name, e
                    )));
                }
            }

            // Resolve function signatures
            for f in &contract.functions {
                for input in &f.inputs {
                    if let Err(e) = self.resolve_type(contract_scope, &input.ty) {
                        self.errors.push(SmartmuvError::ResolutionError(format!(
                            "In function '{}' param '{}': {}",
                            f.name,
                            input.name.as_deref().unwrap_or("?"),
                            e
                        )));
                    }
                }
                for output in &f.outputs {
                    if let Err(e) = self.resolve_type(contract_scope, &output.ty) {
                        self.errors.push(SmartmuvError::ResolutionError(format!(
                            "In function '{}' return: {}",
                            f.name, e
                        )));
                    }
                }
            }

            // Resolve struct fields
            for s in &contract.structs {
                for member in &s.members {
                    if let Some(ty) = &member.ty {
                        if let Err(e) = self.resolve_type(contract_scope, ty) {
                            self.errors.push(SmartmuvError::ResolutionError(format!(
                                "In struct '{}' member '{}': {}",
                                s.name,
                                member.name.as_deref().unwrap_or("?"),
                                e
                            )));
                        }
                    }
                }
            }
        }
    }

    fn resolve_type(&self, scope_index: usize, ty: &Type) -> Result<(), String> {
        match ty {
            Type::UserDefined(name) => {
                if self.resolve_symbol(scope_index, name).is_none() {
                    return Err(format!("Undefined type: {}", name));
                }
            }
            Type::Array(inner) => return self.resolve_type(scope_index, &inner.element),
            Type::Mapping(inner) => {
                self.resolve_type(scope_index, &inner.key)?;
                self.resolve_type(scope_index, &inner.value)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn analyze_bodies(&mut self, source_unit: &mut SourceUnit) {
        // Pass 3: Body Analysis
        // Re-traverse contracts to match scopes created in Pass 1
        // Assumption: Scopes are created in the same order as contracts in source_unit
        let mut scope_index = 1; // 0 is global

        for contract in &mut source_unit.contracts {
            let contract_scope = scope_index;
            scope_index += 1; // Move past contract scope

            for func in &mut contract.functions {
                let func_scope =
                    self.create_scope(Some(contract_scope), ScopeKind::Function(func.name.clone()));

                // Add params to function scope
                for input in &func.inputs {
                    if let Some(name) = &input.name {
                        let symbol = Symbol::Variable(VariableSymbol {
                            name: name.clone(),
                            ty: input.ty.clone(),
                            loc: input.loc.clone(),
                        });
                        self.add_symbol_to_scope(func_scope, name.clone(), symbol);
                    }
                }

                if let Some(body) = &mut func.body {
                    self.analyze_statement(body, func_scope);
                }
            }
        }
    }

    fn analyze_statement(&mut self, stmt: &mut Statement, scope_index: usize) {
        match stmt {
            Statement::Block { statements, .. } => {
                let block_scope = self.create_scope(Some(scope_index), ScopeKind::Block);
                for s in statements {
                    self.analyze_statement(s, block_scope);
                }
            }
            Statement::VariableDefinition { decl, value, .. } => {
                if let Some(expr) = value {
                    self.analyze_expression(expr, scope_index);
                }
                if let Some(name) = &decl.name {
                    let ty = if let Some(t) = &decl.ty {
                        t.clone()
                    } else {
                        self.errors.push(SmartmuvError::ResolutionError(format!(
                            "Missing type for variable '{}'",
                            name
                        )));
                        Type::DynamicBytes
                    };
                    let symbol = Symbol::Variable(VariableSymbol {
                        name: name.clone(),
                        ty,
                        loc: decl.loc.clone(),
                    });
                    self.add_symbol_to_scope(scope_index, name.clone(), symbol);
                }
            }
            Statement::Expression { expr, .. } => {
                self.analyze_expression(expr, scope_index);
            }
            Statement::If {
                cond,
                then_branch,
                else_branch,
                ..
            } => {
                self.analyze_expression(cond, scope_index);
                self.analyze_statement(then_branch, scope_index);
                if let Some(e) = else_branch {
                    self.analyze_statement(e, scope_index);
                }
            }
            Statement::While { cond, body, .. } => {
                self.analyze_expression(cond, scope_index);
                self.analyze_statement(body, scope_index);
            }
            Statement::DoWhile { body, cond, .. } => {
                self.analyze_statement(body, scope_index);
                self.analyze_expression(cond, scope_index);
            }
            Statement::Return { expr, .. } => {
                if let Some(e) = expr {
                    self.analyze_expression(e, scope_index);
                }
            }
            Statement::Emit { event, .. } => {
                self.analyze_expression(event, scope_index);
            }
            Statement::Revert { error, args, .. } => {
                self.analyze_expression(error, scope_index);
                for arg in args {
                    self.analyze_expression(arg, scope_index);
                }
            }
            _ => {}
        }
    }

    fn analyze_expression(&mut self, expr: &mut Expression, scope_index: usize) {
        match expr {
            Expression::Identifier(name, _) => {
                if self.resolve_symbol(scope_index, name).is_none() {
                    self.errors.push(SmartmuvError::ResolutionError(format!(
                        "Undefined symbol: {}",
                        name
                    )));
                }
            }
            Expression::Binary { lhs, rhs, .. } => {
                self.analyze_expression(lhs, scope_index);
                self.analyze_expression(rhs, scope_index);
            }
            Expression::Unary { expr, .. } => {
                self.analyze_expression(expr, scope_index);
            }
            Expression::FunctionCall { func, args, .. } => {
                self.analyze_expression(func, scope_index);
                for arg in args {
                    self.analyze_expression(arg, scope_index);
                }
            }
            Expression::MemberAccess { expr, .. } => {
                self.analyze_expression(expr, scope_index);
            }
            Expression::IndexAccess { expr, index, .. } => {
                self.analyze_expression(expr, scope_index);
                self.analyze_expression(index, scope_index);
            }
            Expression::Tuple { exprs, .. } => {
                for e in exprs.iter_mut().flatten() {
                    self.analyze_expression(e, scope_index);
                }
            }
            Expression::ArrayLiteral { exprs, .. } => {
                for e in exprs {
                    self.analyze_expression(e, scope_index);
                }
            }
            _ => {}
        }
    }

    fn resolve_symbol(&self, start_scope: usize, name: &str) -> Option<SymbolId> {
        let mut current = start_scope;
        loop {
            if let Some(scope) = self.symbol_table.scopes.get(current) {
                if let Some(id) = scope.symbols.get(name) {
                    return Some(*id);
                }
                if let Some(parent) = scope.parent_index {
                    current = parent;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        None
    }

    fn create_scope(&mut self, parent_index: Option<usize>, kind: ScopeKind) -> usize {
        let index = self.symbol_table.scopes.len();
        self.symbol_table.scopes.push(Scope {
            symbols: HashMap::new(),
            parent_index,
            kind,
        });
        index
    }

    fn add_symbol_to_scope(&mut self, scope_index: usize, name: String, symbol: Symbol) {
        let id = self.symbol_table.symbols.len();
        self.symbol_table.symbols.push(symbol);
        if let Some(scope) = self.symbol_table.scopes.get_mut(scope_index) {
            scope.symbols.insert(name, id);
        }
    }
}
