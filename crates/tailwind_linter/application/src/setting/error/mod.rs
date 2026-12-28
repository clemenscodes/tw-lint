use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SettingError {
    StyleSheetAbsence,
    SourcePatternAbsence,
    LanguagePair { language_pair: String },
    ClassExpressionAbsence,
}

impl Layer for SettingError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for SettingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StyleSheetAbsence => formatter.write_str("--css (or css in config) is required"),
            Self::SourcePatternAbsence => {
                formatter.write_str("at least one --source glob (or config source) is required")
            }
            Self::LanguagePair { language_pair } => write!(
                formatter,
                "--include-lang must be id=served, got `{language_pair}`"
            ),
            Self::ClassExpressionAbsence => {
                formatter.write_str("--class-container requires a --class-regex to scan within it")
            }
        }
    }
}

impl core::error::Error for SettingError {}
