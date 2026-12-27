use domain_driven_design_core::layer::{DomainLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum BlockScannerError {
    ContainerExpression { error: regex::Error },
    ClassExpression { error: regex::Error },
}

impl Layer for BlockScannerError {
    type Layer = DomainLayer;
}

impl fmt::Display for BlockScannerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContainerExpression { error } => {
                write!(formatter, "invalid --class-container regex: {error}")
            }
            Self::ClassExpression { error } => {
                write!(formatter, "invalid --class-regex: {error}")
            }
        }
    }
}

impl core::error::Error for BlockScannerError {}
