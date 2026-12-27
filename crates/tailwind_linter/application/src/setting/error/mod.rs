use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::fmt;
use tailwind_linter_core_block::scanner::BlockScannerError;

#[derive(Clone, Debug, PartialEq)]
pub enum SettingError {
    StyleSheetAbsence,
    SourcePatternAbsence,
    LanguagePair { language_pair: String },
    ClassExpressionAbsence,
    BlockScanner { error: BlockScannerError },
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
            Self::BlockScanner { error } => error.fmt(formatter),
        }
    }
}

impl core::error::Error for SettingError {}
