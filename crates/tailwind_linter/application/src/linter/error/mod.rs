use crate::dialogue::Dialogue;
use crate::language_server::LanguageServer;
use crate::linter::ports::LinterPorts;
use crate::source_tree::SourceTree;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::fmt;

pub type LinterPortsError<LinterPortsType> = LinterError<
    <<LinterPortsType as LinterPorts>::Dialogue as Dialogue>::DialogueError,
    <<LinterPortsType as LinterPorts>::LanguageServer as LanguageServer>::LanguageServerError,
    <<LinterPortsType as LinterPorts>::SourceTree as SourceTree>::SourceTreeError,
>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LinterError<DialogueError, LanguageServerError, SourceTreeError> {
    Dialogue { error: DialogueError },
    LanguageServer { error: LanguageServerError },
    SourceTree { error: SourceTreeError },
    BlockAbsence,
}

impl<DialogueError, LanguageServerError, SourceTreeError>
    LinterError<DialogueError, LanguageServerError, SourceTreeError>
{
    const BLOCK_ABSENCE: &str = r"no class blocks matched --class-container: nothing was linted. The regex must match only the macro opener (e.g. `tw!\s*\[`); tw-lint scans for the closing bracket itself.";

    pub(crate) fn wrap_dialogue_error(error: DialogueError) -> Self {
        Self::Dialogue { error }
    }

    pub(crate) fn wrap_language_server_error(error: LanguageServerError) -> Self {
        Self::LanguageServer { error }
    }

    pub(crate) fn wrap_source_tree_error(error: SourceTreeError) -> Self {
        Self::SourceTree { error }
    }
}

impl<DialogueError, LanguageServerError, SourceTreeError> Layer
    for LinterError<DialogueError, LanguageServerError, SourceTreeError>
{
    type Layer = ApplicationLayer;
}

impl<DialogueError, LanguageServerError, SourceTreeError> fmt::Display
    for LinterError<DialogueError, LanguageServerError, SourceTreeError>
where
    DialogueError: fmt::Display,
    LanguageServerError: fmt::Display,
    SourceTreeError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dialogue { error } => error.fmt(formatter),
            Self::LanguageServer { error } => error.fmt(formatter),
            Self::SourceTree { error } => error.fmt(formatter),
            Self::BlockAbsence => formatter.write_str(Self::BLOCK_ABSENCE),
        }
    }
}

impl<DialogueError, LanguageServerError, SourceTreeError> core::error::Error
    for LinterError<DialogueError, LanguageServerError, SourceTreeError>
where
    DialogueError: core::error::Error,
    LanguageServerError: core::error::Error,
    SourceTreeError: core::error::Error,
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_reads_as_the_error_of_its_port() {
        let errors: [LinterError<&str, &str, &str>; 4] = [
            LinterError::wrap_dialogue_error("the output is closed"),
            LinterError::wrap_language_server_error("the server is gone"),
            LinterError::wrap_source_tree_error("the root is absent"),
            LinterError::BlockAbsence,
        ];

        let texts = errors.map(|error| error.to_string());

        assert_eq!(texts[0], "the output is closed");
        assert_eq!(texts[1], "the server is gone");
        assert_eq!(texts[2], "the root is absent");
        assert!(texts[3].starts_with("no class blocks matched --class-container"));
    }
}
