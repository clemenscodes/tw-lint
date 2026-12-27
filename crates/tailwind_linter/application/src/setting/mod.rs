pub mod layer;
pub mod source;

mod error;

pub use error::SettingError;

use crate::lint::scope::LintScope;
use crate::setting::layer::SettingLayer;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tailwind_linter_core_block::pattern::BlockPattern;
use tailwind_linter_core_block::scanner::BlockScanner;

#[derive(Clone, Debug)]
pub struct Setting {
    root: PathBuf,
    style_sheet: PathBuf,
    source_patterns: Vec<String>,
    languages: BTreeMap<String, String>,
    class_expressions: Vec<String>,
    lint_scope: LintScope,
    server_program: PathBuf,
    maybe_node_program: Option<PathBuf>,
}

impl Layer for Setting {
    type Layer = ApplicationLayer;
}

impl Setting {
    const ROOT: &str = ".";
    const SERVER_PROGRAM: &str = "tailwindcss-language-server";

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn style_sheet(&self) -> &Path {
        &self.style_sheet
    }

    pub fn source_patterns(&self) -> &[String] {
        &self.source_patterns
    }

    pub fn languages(&self) -> &BTreeMap<String, String> {
        &self.languages
    }

    pub fn class_expressions(&self) -> &[String] {
        &self.class_expressions
    }

    pub fn lint_scope(&self) -> &LintScope {
        &self.lint_scope
    }

    pub fn server_program(&self) -> &Path {
        &self.server_program
    }

    pub fn maybe_node_program(&self) -> Option<&Path> {
        self.maybe_node_program.as_deref()
    }

    fn try_parse_languages(
        language_pairs: Vec<String>,
    ) -> Result<BTreeMap<String, String>, SettingError> {
        language_pairs
            .into_iter()
            .map(|language_pair| match language_pair.split_once('=') {
                Some((language, server_language)) => {
                    Ok((String::from(language), String::from(server_language)))
                }
                None => Err(SettingError::LanguagePair { language_pair }),
            })
            .collect()
    }

    fn try_compose_block_scope(
        container_expression: String,
        class_expressions: Vec<String>,
    ) -> Result<LintScope, SettingError> {
        let mut class_expressions = class_expressions.into_iter();
        let class_expression = class_expressions
            .next()
            .ok_or(SettingError::ClassExpressionAbsence)?;
        let block_pattern = BlockPattern::from((container_expression, class_expression));
        BlockScanner::try_from(block_pattern)
            .map(|block_scanner| LintScope::Blocks { block_scanner })
            .map_err(|error| SettingError::BlockScanner { error })
    }
}

impl TryFrom<SettingLayer> for Setting {
    type Error = SettingError;

    fn try_from(setting_layer: SettingLayer) -> Result<Self, Self::Error> {
        let style_sheet = setting_layer
            .style_sheet
            .ok_or(SettingError::StyleSheetAbsence)?;
        if setting_layer.source_patterns.is_empty() {
            return Err(SettingError::SourcePatternAbsence);
        }
        let languages = Self::try_parse_languages(setting_layer.language_pairs)?;
        let class_expressions = setting_layer.class_expressions;
        let setting = Self {
            root: setting_layer.root.unwrap_or(PathBuf::from(Self::ROOT)),
            style_sheet,
            source_patterns: setting_layer.source_patterns,
            languages,
            class_expressions,
            lint_scope: LintScope::Documents,
            server_program: setting_layer
                .server_program
                .unwrap_or(PathBuf::from(Self::SERVER_PROGRAM)),
            maybe_node_program: setting_layer.node_program,
        };
        match setting_layer.container_expression {
            Some(container_expression) => {
                let class_expressions = setting.class_expressions;
                Self::try_compose_block_scope(container_expression, class_expressions).map(
                    |lint_scope| Self {
                        languages: BTreeMap::new(),
                        class_expressions: Vec::new(),
                        lint_scope,
                        ..setting
                    },
                )
            }
            None => Ok(setting),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

        pub(super) fn setting_layer_factory() -> SettingLayer {
            SettingLayer {
                root: Some(PathBuf::from("/root")),
                style_sheet: Some(PathBuf::from("tailwind.css")),
                source_patterns: vec![String::from("src/**/*.rs")],
                language_pairs: vec![String::from("rust=html")],
                class_expressions: vec![String::from(r#""([^"]*)""#)],
                ..SettingLayer::default()
            }
        }
    }

    #[test]
    fn a_setting_without_a_container_lints_documents() {
        let setting_layer = fixture::setting_layer_factory();

        let setting = Setting::try_from(setting_layer).unwrap();

        assert!(matches!(setting.lint_scope(), LintScope::Documents));
        assert_eq!(setting.root(), Path::new("/root"));
        assert_eq!(setting.style_sheet(), Path::new("tailwind.css"));
        assert_eq!(setting.source_patterns(), ["src/**/*.rs"]);
        assert_eq!(setting.languages()["rust"], "html");
        assert_eq!(setting.class_expressions(), [r#""([^"]*)""#]);
    }

    #[test]
    fn a_setting_with_a_container_lints_blocks() {
        let setting_layer = SettingLayer {
            container_expression: Some(String::from(r"tw!\[")),
            ..fixture::setting_layer_factory()
        };

        let setting = Setting::try_from(setting_layer).unwrap();

        assert!(matches!(setting.lint_scope(), LintScope::Blocks { .. }));
        assert!(setting.languages().is_empty());
        assert!(setting.class_expressions().is_empty());
    }

    #[test]
    fn an_empty_layer_receives_the_values_of_its_fallback() {
        let setting_layer = SettingLayer {
            root: Some(PathBuf::from("/tree")),
            source_patterns: vec![String::from("*.html")],
            ..SettingLayer::default()
        };

        let next_layer = setting_layer | fixture::setting_layer_factory();

        let expectation = SettingLayer {
            root: Some(PathBuf::from("/tree")),
            source_patterns: vec![String::from("*.html")],
            ..fixture::setting_layer_factory()
        };
        assert_eq!(next_layer, expectation);
    }

    #[test]
    fn the_program_of_the_server_has_a_default() {
        let setting_layer = SettingLayer {
            root: None,
            node_program: Some(PathBuf::from("/bin/node")),
            ..fixture::setting_layer_factory()
        };

        let setting = Setting::try_from(setting_layer).unwrap();

        let server_program = Path::new("tailwindcss-language-server");
        assert_eq!(setting.server_program(), server_program);
        assert_eq!(setting.maybe_node_program(), Some(Path::new("/bin/node")));
        assert_eq!(setting.root(), Path::new("."));
    }

    #[test]
    fn a_layer_that_leaves_out_a_required_value_is_an_error() {
        let setting_layer = fixture::setting_layer_factory();
        let setting_layers = [
            SettingLayer::default(),
            SettingLayer {
                source_patterns: Vec::new(),
                ..setting_layer.clone()
            },
            SettingLayer {
                language_pairs: vec![String::from("rust")],
                ..setting_layer.clone()
            },
            SettingLayer {
                container_expression: Some(String::from("x")),
                class_expressions: Vec::new(),
                ..setting_layer.clone()
            },
            SettingLayer {
                container_expression: Some(String::from("(")),
                ..setting_layer
            },
        ];

        let texts = setting_layers
            .map(|setting_layer| Setting::try_from(setting_layer).unwrap_err().to_string());

        assert_eq!(texts[0], "--css (or css in config) is required");
        let expectation = "at least one --source glob (or config source) is required";
        assert_eq!(texts[1], expectation);
        assert_eq!(texts[2], "--include-lang must be id=served, got `rust`");
        let expectation = "--class-container requires a --class-regex to scan within it";
        assert_eq!(texts[3], expectation);
        assert!(texts[4].starts_with("invalid --class-container regex"));
    }
}
