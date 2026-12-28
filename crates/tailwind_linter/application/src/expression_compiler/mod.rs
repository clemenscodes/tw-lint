pub mod expression;

use crate::expression_compiler::expression::Expression;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait ExpressionCompiler: DrivenPort {
    type Expression: Expression;
    type ExpressionError: Error;

    fn try_compile_expression(
        &self,
        expression_text: &str,
    ) -> Result<Self::Expression, Self::ExpressionError>;
}
