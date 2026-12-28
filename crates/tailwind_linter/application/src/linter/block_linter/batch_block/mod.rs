use crate::linter::block_linter::location::BlockLocation;
use crate::source_tree::path::SourcePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_block::Block;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct BatchBlock {
    source_path: SourcePath,
    block: Block,
}

impl Layer for BatchBlock {
    type Layer = ApplicationLayer;
}

impl BatchBlock {
    pub(crate) fn source_path(&self) -> &SourcePath {
        &self.source_path
    }

    pub(crate) fn block(&self) -> &Block {
        &self.block
    }

    pub(crate) fn location(&self) -> BlockLocation {
        BlockLocation::from((&self.source_path, &self.block))
    }
}

impl From<(SourcePath, Block)> for BatchBlock {
    fn from((source_path, block): (SourcePath, Block)) -> Self {
        Self { source_path, block }
    }
}
