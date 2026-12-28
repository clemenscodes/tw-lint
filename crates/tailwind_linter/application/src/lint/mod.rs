pub mod mode;
pub mod scope;

use crate::lint::mode::LintMode;
use crate::lint::scope::LintScope;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Lint {
    mode: LintMode,
    scope: LintScope,
}

impl Layer for Lint {
    type Layer = ApplicationLayer;
}

impl Lint {
    pub(crate) fn mode(&self) -> LintMode {
        self.mode
    }

    pub(crate) fn scope(&self) -> &LintScope {
        &self.scope
    }
}

impl From<(LintMode, LintScope)> for Lint {
    fn from((mode, scope): (LintMode, LintScope)) -> Self {
        Self { mode, scope }
    }
}
