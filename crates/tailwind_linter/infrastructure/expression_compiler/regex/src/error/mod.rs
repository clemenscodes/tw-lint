use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct ExpressionError {
    error: regex::Error,
}

impl Layer for ExpressionError {
    type Layer = InfrastructureLayer;
}

impl From<regex::Error> for ExpressionError {
    fn from(error: regex::Error) -> Self {
        Self { error }
    }
}

impl fmt::Display for ExpressionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(formatter)
    }
}

impl core::error::Error for ExpressionError {}
