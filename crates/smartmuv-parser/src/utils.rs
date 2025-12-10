use crate::{ImportResolver, ParserError};

pub struct NoOpImportResolver;

impl ImportResolver for NoOpImportResolver {
    fn resolve(&self, _path: &str) -> Result<String, ParserError> {
        Err(ParserError::ImportError(
            "Imports not supported".to_string(),
        ))
    }
}
