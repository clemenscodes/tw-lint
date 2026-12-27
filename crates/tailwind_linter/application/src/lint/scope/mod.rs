use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_block::scanner::BlockScanner;

#[derive(Clone, Debug)]
pub enum LintScope {
    Blocks { block_scanner: BlockScanner },
    Documents,
}

impl Layer for LintScope {
    type Layer = ApplicationLayer;
}
