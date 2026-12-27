use domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum LintMode {
    #[default]
    Check,
    Fix,
    Resolution,
}

impl Layer for LintMode {
    type Layer = ApplicationLayer;
}
