use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::Deserialize;
use std::path::PathBuf;
use tailwind_linter_application::setting::layer::SettingLayer;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Document {
    root: Option<PathBuf>,
    #[serde(rename = "css")]
    style_sheet: Option<PathBuf>,
    #[serde(rename = "source")]
    source_patterns: Vec<String>,
    #[serde(rename = "include_lang")]
    language_pairs: Vec<String>,
    #[serde(rename = "class_regex")]
    class_expressions: Vec<String>,
    #[serde(rename = "class_container")]
    container_expression: Option<String>,
    #[serde(rename = "server")]
    server_program: Option<PathBuf>,
    #[serde(rename = "node")]
    node_program: Option<PathBuf>,
}

impl Layer for Document {
    type Layer = InfrastructureLayer;
}

impl From<Document> for SettingLayer {
    fn from(document: Document) -> Self {
        Self {
            root: document.root,
            style_sheet: document.style_sheet,
            source_patterns: document.source_patterns,
            language_pairs: document.language_pairs,
            class_expressions: document.class_expressions,
            container_expression: document.container_expression,
            server_program: document.server_program,
            node_program: document.node_program,
        }
    }
}
