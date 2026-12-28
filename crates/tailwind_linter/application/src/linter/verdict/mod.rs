use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Verdict {
    Acceptance,
    Violation,
}

impl Layer for Verdict {
    type Layer = ApplicationLayer;
}

impl From<usize> for Verdict {
    fn from(violation_count: usize) -> Self {
        match violation_count {
            0 => Self::Acceptance,
            _ => Self::Violation,
        }
    }
}
