use crate::language_server::document_finding::DocumentFinding;
use crate::source_tree::path::SourcePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Entry {
    SourceHeading {
        source_path: SourcePath,
    },
    Suggestion {
        line: usize,
        statement: String,
    },
    Conflict {
        line: usize,
        left_class: String,
        right_class: String,
    },
    Fix {
        line: usize,
        statement: String,
    },
    DocumentFinding {
        source_path: SourcePath,
        document_finding: DocumentFinding,
    },
    CheckSummary {
        suggestion_count: usize,
        conflict_count: usize,
    },
    FixSummary {
        fix_count: usize,
        layout_count: usize,
        conflict_count: usize,
    },
    ResolutionSummary {
        class_count: usize,
    },
}

impl Layer for Entry {
    type Layer = ApplicationLayer;
}
