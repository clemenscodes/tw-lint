use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum FindingCacheError {
    DirectoryAbsence,
    ProgramPath {
        error: io::Error,
    },
    ProgramAbsence {
        path: PathBuf,
    },
    Import {
        path: PathBuf,
        statement: String,
    },
    File {
        path: PathBuf,
        error: io::Error,
    },
    Syntax {
        path: PathBuf,
        error: serde_json::Error,
    },
    RevisionChange,
}

impl Layer for FindingCacheError {
    type Layer = InfrastructureLayer;
}

impl From<io::Error> for FindingCacheError {
    fn from(error: io::Error) -> Self {
        Self::ProgramPath { error }
    }
}

impl fmt::Display for FindingCacheError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectoryAbsence => {
                formatter.write_str("cache: neither XDG_CACHE_HOME nor HOME names a directory")
            }
            Self::ProgramPath { error } => {
                write!(formatter, "cache: resolving the path of tw-lint: {error}")
            }
            Self::ProgramAbsence { path } => {
                write!(
                    formatter,
                    "cache: no program {} on the PATH",
                    path.display()
                )
            }
            Self::Import { path, statement } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "cache: {path_text}: not usable with `{statement}`"
                )
            }
            Self::File { path, error } => write!(formatter, "cache: {}: {error}", path.display()),
            Self::Syntax { path, error } => write!(formatter, "cache: {}: {error}", path.display()),
            Self::RevisionChange => formatter
                .write_str("cache: the style sheet or a program changed during the inspection"),
        }
    }
}

impl core::error::Error for FindingCacheError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absent_path_of_the_program_reads_as_its_error() {
        let error = io::Error::other("an error");

        let error = FindingCacheError::from(error);

        assert_eq!(
            error.to_string(),
            "cache: resolving the path of tw-lint: an error"
        );
    }
}
