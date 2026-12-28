pub mod expression;

mod error;

pub use error::ExpressionError;

use crate::expression::Expression;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use regex::Regex;
use tailwind_linter_application::expression_compiler::ExpressionCompiler as ExpressionCompilerPort;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ExpressionCompiler;

impl Layer for ExpressionCompiler {
    type Layer = InfrastructureLayer;
}

impl Adapter for ExpressionCompiler {}

impl Port for ExpressionCompiler {}

impl DrivenPort for ExpressionCompiler {}

impl ExpressionCompilerPort for ExpressionCompiler {
    type Expression = Expression;
    type ExpressionError = ExpressionError;

    fn try_compile_expression(
        &self,
        expression_text: &str,
    ) -> Result<Self::Expression, Self::ExpressionError> {
        Regex::new(expression_text)
            .map(Expression::from)
            .map_err(ExpressionError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invalid_expression_is_an_error() {
        let outcome = ExpressionCompiler.try_compile_expression("(");

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("regex parse error"));
    }
}
