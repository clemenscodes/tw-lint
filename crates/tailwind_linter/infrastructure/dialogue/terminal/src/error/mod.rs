use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum DialogueError {
    Input { error: io::Error },
    Output { error: io::Error },
}

impl Layer for DialogueError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for DialogueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input { error } => write!(formatter, "reading the answer: {error}"),
            Self::Output { error } => write!(formatter, "writing the report: {error}"),
        }
    }
}

impl core::error::Error for DialogueError {}
