use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SettingSourceError {
    File { path: PathBuf, error: io::Error },
    Syntax { error: toml::de::Error },
}

impl Layer for SettingSourceError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for SettingSourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, error } => {
                write!(formatter, "reading config {}: {error}", path.display())
            }
            Self::Syntax { error } => write!(formatter, "parsing config toml: {error}"),
        }
    }
}

impl core::error::Error for SettingSourceError {}
