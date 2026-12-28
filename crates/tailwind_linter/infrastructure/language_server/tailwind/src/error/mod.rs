use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use lsp_server::ResponseError;
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;

#[derive(Debug)]
pub enum LanguageServerError {
    Root {
        path: PathBuf,
        error: io::Error,
    },
    Path {
        path: PathBuf,
    },
    Program {
        path: PathBuf,
        error: io::Error,
    },
    Transport {
        error: io::Error,
    },
    ConnectionEnd,
    Silence,
    Project {
        statement: String,
    },
    Response {
        method: String,
        error: ResponseError,
    },
    Syntax {
        error: serde_json::Error,
    },
}

impl Layer for LanguageServerError {
    type Layer = InfrastructureLayer;
}

impl From<io::Error> for LanguageServerError {
    fn from(error: io::Error) -> Self {
        Self::Transport { error }
    }
}

impl From<serde_json::Error> for LanguageServerError {
    fn from(error: serde_json::Error) -> Self {
        Self::Syntax { error }
    }
}

impl From<RecvTimeoutError> for LanguageServerError {
    fn from(error: RecvTimeoutError) -> Self {
        match error {
            RecvTimeoutError::Timeout => Self::Silence,
            RecvTimeoutError::Disconnected => Self::ConnectionEnd,
        }
    }
}

impl fmt::Display for LanguageServerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root { path, error } => {
                write!(formatter, "canonicalizing root {}: {error}", path.display())
            }
            Self::Path { path } => {
                write!(formatter, "non-absolute path {}", path.display())
            }
            Self::Program { path, error } => {
                let path_text = path.display();
                write!(formatter, "spawning language server `{path_text}`: {error}")
            }
            Self::Transport { error } => {
                write!(formatter, "speaking to the language server: {error}")
            }
            Self::ConnectionEnd => formatter.write_str("the language server closed the connection"),
            Self::Silence => formatter.write_str("the language server sent no message in time"),
            Self::Project { statement } => {
                write!(formatter, "loading the Tailwind project: {statement}")
            }
            Self::Response { method, error } => {
                write!(formatter, "server error for {method}: {}", error.message)
            }
            Self::Syntax { error } => {
                write!(
                    formatter,
                    "parsing the answer of the language server: {error}"
                )
            }
        }
    }
}

impl core::error::Error for LanguageServerError {}
