use crate::source_tree::path::SourcePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Question {
    source_path: SourcePath,
    line: usize,
    left_class: String,
    right_class: String,
}

impl Layer for Question {
    type Layer = ApplicationLayer;
}

impl Question {
    pub fn source_path(&self) -> &SourcePath {
        &self.source_path
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn left_class(&self) -> &str {
        &self.left_class
    }

    pub fn right_class(&self) -> &str {
        &self.right_class
    }
}

impl From<(SourcePath, usize, [String; 2])> for Question {
    fn from((source_path, line, classes): (SourcePath, usize, [String; 2])) -> Self {
        let [left_class, right_class] = classes;
        Self {
            source_path,
            line,
            left_class,
            right_class,
        }
    }
}
