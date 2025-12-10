use crate::context::ParsingContext;
use crate::error::ParserError;
use smartmuv_core::types::{
    ArrayLength, ArrayType, ElementaryType, MappingType, PrimitiveKind, Type as CoreType,
};
use solang_parser::pt::{Expression, Type as SolangType};

pub struct TypeMapper<'a> {
    context: &'a ParsingContext,
    recursion_limit: usize,
}

impl<'a> TypeMapper<'a> {
    pub fn new(context: &'a ParsingContext, recursion_limit: usize) -> Self {
        Self {
            context,
            recursion_limit,
        }
    }

    pub fn convert(&self, expr: &Expression) -> Result<CoreType, ParserError> {
        self.convert_recursive(expr, 0)
    }

    fn convert_recursive(&self, expr: &Expression, depth: usize) -> Result<CoreType, ParserError> {
        if depth > self.recursion_limit {
            return Err(ParserError::RecursionLimitExceeded(format!(
                "Depth {}",
                depth
            )));
        }

        match expr {
            Expression::Type(_, ty) => self.convert_solang_type(ty, depth),
            Expression::Variable(id) => self.resolve_user_type(&id.name),
            Expression::ArraySubscript(_, base, index) => {
                let element_type = self.convert_recursive(base, depth + 1)?;
                let length = if let Some(idx) = index {
                    if let Expression::NumberLiteral(_, val, ..) = idx.as_ref() {
                        let len = val.parse::<u64>().map_err(|_| {
                            ParserError::SyntaxError("Invalid array length".to_string())
                        })?;
                        ArrayLength::Fixed(len)
                    } else {
                        return Err(ParserError::UnsupportedFeature(
                            "Only literal array lengths supported".to_string(),
                        ));
                    }
                } else {
                    ArrayLength::Dynamic
                };
                Ok(CoreType::Array(Box::new(ArrayType {
                    element: element_type,
                    length,
                })))
            }
            _ => Err(ParserError::SyntaxError(format!(
                "Invalid type expression: {:?}",
                expr
            ))),
        }
    }

    fn convert_solang_type(&self, ty: &SolangType, depth: usize) -> Result<CoreType, ParserError> {
        match ty {
            SolangType::Uint(bits) => Ok(CoreType::Elementary(ElementaryType {
                kind: PrimitiveKind::Uint,
                byte_size: (bits / 8) as u8,
            })),
            SolangType::Int(bits) => Ok(CoreType::Elementary(ElementaryType {
                kind: PrimitiveKind::Int,
                byte_size: (bits / 8) as u8,
            })),
            SolangType::Address | SolangType::AddressPayable => {
                Ok(CoreType::Elementary(ElementaryType {
                    kind: PrimitiveKind::Address,
                    byte_size: 20,
                }))
            }
            SolangType::Bool => Ok(CoreType::Elementary(ElementaryType {
                kind: PrimitiveKind::Bool,
                byte_size: 1,
            })),
            SolangType::Bytes(len) => Ok(CoreType::Elementary(ElementaryType {
                kind: PrimitiveKind::FixedBytes(*len),
                byte_size: *len,
            })),
            SolangType::DynamicBytes => Ok(CoreType::Elementary(ElementaryType {
                kind: PrimitiveKind::Bytes,
                byte_size: 0, // Dynamic
            })),
            SolangType::String => Ok(CoreType::DynamicString),
            SolangType::Mapping { key, value, .. } => {
                let key_type = self.convert_recursive(key, depth + 1)?;
                let value_type = self.convert_recursive(value, depth + 1)?;
                Ok(CoreType::Mapping(Box::new(MappingType {
                    key: key_type,
                    value: value_type,
                })))
            }
            _ => Err(ParserError::UnsupportedFeature(format!(
                "Type not supported: {:?}",
                ty
            ))),
        }
    }

    fn resolve_user_type(&self, name: &str) -> Result<CoreType, ParserError> {
        if let Some(ty) = self.context.resolve_type(name) {
            Ok(ty.clone())
        } else {
            // Return UserDefined so Analyzer can validate it
            Ok(CoreType::UserDefined(name.to_string()))
        }
    }
}
