use crate::source_tree::path::SourcePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_block::Block;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct BlockLocation {
    source_path: SourcePath,
    start_offset: usize,
}

impl Layer for BlockLocation {
    type Layer = ApplicationLayer;
}

impl From<(&SourcePath, &Block)> for BlockLocation {
    fn from((source_path, block): (&SourcePath, &Block)) -> Self {
        Self {
            source_path: source_path.clone(),
            start_offset: block.span().start_offset(),
        }
    }
}
