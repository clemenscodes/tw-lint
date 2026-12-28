use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::ops::BitOr;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SettingLayer {
    pub root: Option<PathBuf>,
    pub style_sheet: Option<PathBuf>,
    pub source_patterns: Vec<String>,
    pub language_pairs: Vec<String>,
    pub class_expressions: Vec<String>,
    pub container_expression: Option<String>,
    pub server_program: Option<PathBuf>,
    pub node_program: Option<PathBuf>,
}

impl Layer for SettingLayer {
    type Layer = ApplicationLayer;
}

impl BitOr for SettingLayer {
    type Output = Self;

    fn bitor(self, fallback: Self) -> Self::Output {
        let select_texts = |texts: Vec<String>, fallback_texts: Vec<String>| match texts.is_empty()
        {
            true => fallback_texts,
            false => texts,
        };
        Self {
            root: self.root.or(fallback.root),
            style_sheet: self.style_sheet.or(fallback.style_sheet),
            source_patterns: select_texts(self.source_patterns, fallback.source_patterns),
            language_pairs: select_texts(self.language_pairs, fallback.language_pairs),
            class_expressions: select_texts(self.class_expressions, fallback.class_expressions),
            container_expression: self.container_expression.or(fallback.container_expression),
            server_program: self.server_program.or(fallback.server_program),
            node_program: self.node_program.or(fallback.node_program),
        }
    }
}
