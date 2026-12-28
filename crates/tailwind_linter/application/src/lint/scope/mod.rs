pub mod pattern;

use crate::lint::scope::pattern::BlockPattern;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LintScope {
    Blocks { block_pattern: BlockPattern },
    Documents,
}

impl Layer for LintScope {
    type Layer = ApplicationLayer;
}
