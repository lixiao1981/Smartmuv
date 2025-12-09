use crate::{ParserConfig, ParserError};
use crate::context::{ParsingContext, Symbol};
use crate::mapper::TypeMapper;
use smartmuv_core::ir::{ContractIR, StateVariableIR, InheritanceInfo};
use smartmuv_core::types::SourceLocation;
use solang_parser::pt::{SourceUnit, SourceUnitPart, ContractPart, Loc};

pub struct SourceParser {
    config: ParserConfig,
    context: ParsingContext,
}

impl SourceParser {
    pub fn new(config: ParserConfig) -> Self {
        Self {
            config,
            context: ParsingContext::new(),
        }
    }

    pub fn parse_str(&mut self, source: &str) -> Result<ContractIR, ParserError> {
        let (pt, _comments) = solang_parser::parse(source, 0)
            .map_err(|d| ParserError::SyntaxError(format!("{:?}", d)))?;
        
        // Pass 1: Collect symbols
        self.collect_symbols(&pt)?;

        // Pass 2: Convert contract
        self.convert_contract(&pt)
    }

    fn collect_symbols(&mut self, pt: &SourceUnit) -> Result<(), ParserError> {
        for part in &pt.0 {
            match part {
                SourceUnitPart::ContractDefinition(def) => {
                    if let Some(name) = &def.name {
                        self.context.add_symbol(name.name.clone(), Symbol::Contract(name.name.clone()));
                    }
                }
                SourceUnitPart::StructDefinition(def) => {
                    if let Some(name) = &def.name {
                        self.context.add_symbol(name.name.clone(), Symbol::Struct(name.name.clone()));
                    }
                }
                SourceUnitPart::EnumDefinition(def) => {
                    if let Some(name) = &def.name {
                        self.context.add_symbol(name.name.clone(), Symbol::Enum(name.name.clone()));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn convert_contract(&self, pt: &SourceUnit) -> Result<ContractIR, ParserError> {
        for part in &pt.0 {
            if let SourceUnitPart::ContractDefinition(def) = part {
                let name = def.name.as_ref().map(|n| n.name.clone()).unwrap_or_default();
                let mut state_variables = Vec::new();
                let mapper = TypeMapper::new(&self.context, self.config.recursion_limit);

                for part in &def.parts {
                    if let ContractPart::VariableDefinition(var) = part {
                        let ty = mapper.convert(&var.ty)?;
                        state_variables.push(StateVariableIR {
                            name: var.name.as_ref().map(|n| n.name.clone()).unwrap_or_default(),
                            ty,
                            defined_in: name.clone(),
                            is_immutable: false, // TODO: Check attributes
                            is_constant: false, // TODO: Check attributes
                            source_loc: self.convert_loc(&var.loc),
                        });
                    }
                }

                let mut base_contracts = Vec::new();
                for base in &def.base {
                    // base.name is IdentifierPath which has `identifiers` vec
                    if let Some(ident) = base.name.identifiers.last() {
                        base_contracts.push(ident.name.clone());
                    }
                }

                return Ok(ContractIR {
                    name,
                    inheritance: InheritanceInfo {
                        base_contracts,
                        linearization: vec![], // Linearization requires full resolution, leaving empty for MVP
                    },
                    state_variables,
                    functions: vec![],
                    constructor: None,
                });
            }
        }
        Err(ParserError::SyntaxError("No contract found".to_string()))
    }

    fn convert_loc(&self, loc: &Loc) -> SourceLocation {
        match loc {
            Loc::File(file_id, start, end) => SourceLocation {
                file_id: *file_id,
                start: *start,
                end: *end,
            },
            _ => SourceLocation { file_id: 0, start: 0, end: 0 },
        }
    }
}
