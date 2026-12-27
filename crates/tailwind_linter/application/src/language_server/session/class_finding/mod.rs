use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_finding::Finding;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassFinding {
    list_index: usize,
    finding: Finding,
}

impl Layer for ClassFinding {
    type Layer = ApplicationLayer;
}

impl ClassFinding {
    pub fn list_index(&self) -> usize {
        self.list_index
    }

    pub fn finding(&self) -> &Finding {
        &self.finding
    }
}

impl From<(usize, Finding)> for ClassFinding {
    fn from((list_index, finding): (usize, Finding)) -> Self {
        Self {
            list_index,
            finding,
        }
    }
}
