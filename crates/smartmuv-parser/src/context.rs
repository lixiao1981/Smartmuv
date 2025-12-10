use smartmuv_core::types::Type;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Symbol {
    Struct(String),   // Name
    Enum(String),     // Name
    Contract(String), // Name
}

pub struct ParsingContext {
    /// Symbol table mapping names to Symbols
    symbols: HashMap<String, Symbol>,
    /// Resolved types cache
    resolved_types: HashMap<String, Type>,
}

impl Default for ParsingContext {
    fn default() -> Self {
        Self::new()
    }
}

impl ParsingContext {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            resolved_types: HashMap::new(),
        }
    }

    pub fn add_symbol(&mut self, name: String, symbol: Symbol) {
        self.symbols.insert(name, symbol);
    }

    pub fn get_symbol(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }

    pub fn add_resolved_type(&mut self, name: String, ty: Type) {
        self.resolved_types.insert(name, ty);
    }

    pub fn resolve_type(&self, name: &str) -> Option<&Type> {
        self.resolved_types.get(name)
    }
}
