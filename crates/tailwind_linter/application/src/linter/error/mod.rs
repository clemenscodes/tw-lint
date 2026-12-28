use crate::dialogue::Dialogue;
use crate::expression_compiler::ExpressionCompiler;
use crate::language_server::LanguageServer;
use crate::linter::ports::LinterPorts;
use crate::source_tree::SourceTree;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

pub type LinterPortsError<LinterPortsType> = LinterError<
    <<LinterPortsType as LinterPorts>::Dialogue as Dialogue>::DialogueError,
    <<LinterPortsType as LinterPorts>::ExpressionCompiler as ExpressionCompiler>::ExpressionError,
    <<LinterPortsType as LinterPorts>::LanguageServer as LanguageServer>::LanguageServerError,
    <<LinterPortsType as LinterPorts>::SourceTree as SourceTree>::SourceTreeError,
>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LinterError<DialogueError, ExpressionError, LanguageServerError, SourceTreeError> {
    Dialogue { error: DialogueError },
    ContainerExpression { error: ExpressionError },
    ClassExpression { error: ExpressionError },
    LanguageServer { error: LanguageServerError },
    SourceTree { error: SourceTreeError },
    BlockAbsence,
}

impl<DialogueError, ExpressionError, LanguageServerError, SourceTreeError>
    LinterError<DialogueError, ExpressionError, LanguageServerError, SourceTreeError>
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

impl<DialogueError, ExpressionError, LanguageServerError, SourceTreeError> Layer
    for LinterError<DialogueError, ExpressionError, LanguageServerError, SourceTreeError>
{
    type Layer = ApplicationLayer;
}

impl<DialogueError, ExpressionError, LanguageServerError, SourceTreeError> fmt::Display
    for LinterError<DialogueError, ExpressionError, LanguageServerError, SourceTreeError>
where
    DialogueError: fmt::Display,
    ExpressionError: fmt::Display,
    LanguageServerError: fmt::Display,
    SourceTreeError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dialogue { error } => error.fmt(formatter),
            Self::ContainerExpression { error } => {
                write!(formatter, "invalid --class-container regex: {error}")
            }
            Self::ClassExpression { error } => {
                write!(formatter, "invalid --class-regex: {error}")
            }
            Self::LanguageServer { error } => error.fmt(formatter),
            Self::SourceTree { error } => error.fmt(formatter),
            Self::BlockAbsence => formatter.write_str(Self::BLOCK_ABSENCE),
        }
    }
}

impl<DialogueError, ExpressionError, LanguageServerError, SourceTreeError> core::error::Error
    for LinterError<DialogueError, ExpressionError, LanguageServerError, SourceTreeError>
where
    DialogueError: core::error::Error,
    ExpressionError: core::error::Error,
    LanguageServerError: core::error::Error,
    SourceTreeError: core::error::Error,
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_reads_as_the_error_of_its_port() {
        let errors: [LinterError<&str, &str, &str, &str>; 6] = [
            LinterError::wrap_dialogue_error("the output is closed"),
            LinterError::wrap_language_server_error("the server is gone"),
            LinterError::wrap_source_tree_error("the root is absent"),
            LinterError::BlockAbsence,
            LinterError::ContainerExpression { error: "a group" },
            LinterError::ClassExpression { error: "a group" },
        ];

        let texts = errors.map(|error| error.to_string());

        assert_eq!(texts[0], "the output is closed");
        assert_eq!(texts[1], "the server is gone");
        assert_eq!(texts[2], "the root is absent");
        assert!(texts[3].starts_with("no class blocks matched --class-container"));
        assert_eq!(texts[4], "invalid --class-container regex: a group");
        assert_eq!(texts[5], "invalid --class-regex: a group");
    }
}
