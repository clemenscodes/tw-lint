use domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Severity {
    Violation,
    Remark,
}

impl Layer for Severity {
    type Layer = ApplicationLayer;
}
