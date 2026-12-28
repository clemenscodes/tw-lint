use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::PathBuf;
use tailwind_linter_application::source_tree::path::SourcePath;

#[derive(Debug)]
pub enum SourceTreeError {
    Root { path: PathBuf, error: io::Error },
    Pattern { error: glob::PatternError },
    Entry { error: glob::GlobError },
    File { path: PathBuf, error: io::Error },
}

impl Layer for SourceTreeError {
    type Layer = InfrastructureLayer;
}

impl From<(&SourcePath, io::Error)> for SourceTreeError {
    fn from((source_path, error): (&SourcePath, io::Error)) -> Self {
        let path = source_path.absolute_path().to_path_buf();
        Self::File { path, error }
    }
}

impl fmt::Display for SourceTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root { path, error } => {
                write!(formatter, "canonicalizing root {}: {error}", path.display())
            }
            Self::Pattern { error } => write!(formatter, "invalid --source glob: {error}"),
            Self::Entry { error } => error.fmt(formatter),
            Self::File { path, error } => write!(formatter, "{}: {error}", path.display()),
        }
    }
}

impl core::error::Error for SourceTreeError {}
