use crate::source_tree::path::SourcePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_block::source_text::SourceText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceDocument {
    source_path: SourcePath,
    source_text: SourceText,
}

impl Layer for SourceDocument {
    type Layer = ApplicationLayer;
}

impl SourceDocument {
    pub fn source_path(&self) -> &SourcePath {
        &self.source_path
    }

    pub fn text(&self) -> &str {
        self.source_text.text()
    }

    pub(crate) fn source_text(&self) -> &SourceText {
        &self.source_text
    }
}

impl From<(SourcePath, String)> for SourceDocument {
    fn from((source_path, text): (SourcePath, String)) -> Self {
        let source_text = SourceText::from(text);
        Self::from((source_path, source_text))
    }
}

impl From<(SourcePath, SourceText)> for SourceDocument {
    fn from((source_path, source_text): (SourcePath, SourceText)) -> Self {
        Self {
            source_path,
            source_text,
        }
    }
}
