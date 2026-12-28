use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::fmt;
use tailwind_linter_application::linter::error::LinterError;
use tailwind_linter_application::setting::SettingError;
use tailwind_linter_infrastructure_dialogue_terminal::DialogueError;
use tailwind_linter_infrastructure_expression_compiler_regex::ExpressionError;
use tailwind_linter_infrastructure_language_server_tailwind::LanguageServerError;
use tailwind_linter_infrastructure_setting_source_toml::SettingSourceError;
use tailwind_linter_infrastructure_source_tree_file_system::SourceTreeError;

type AdapterError = LinterError<
    DialogueError,
    ExpressionError,
    LanguageServerError,
    SourceTreeError,
>;

#[derive(Debug)]
pub(crate) enum CommandLineError {
    SettingSource { error: SettingSourceError },
    Setting { error: SettingError },
    Linter { error: AdapterError },
}

impl Layer for CommandLineError {
    type Layer = PresentationLayer;
}

impl From<SettingSourceError> for CommandLineError {
    fn from(error: SettingSourceError) -> Self {
        Self::SettingSource { error }
    }
}

impl From<SettingError> for CommandLineError {
    fn from(error: SettingError) -> Self {
        Self::Setting { error }
    }
}

impl From<AdapterError> for CommandLineError {
    fn from(error: AdapterError) -> Self {
        Self::Linter { error }
    }
}

impl fmt::Display for CommandLineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SettingSource { error } => error.fmt(formatter),
            Self::Setting { error } => error.fmt(formatter),
            Self::Linter { error } => error.fmt(formatter),
        }
    }
}

impl core::error::Error for CommandLineError {}
