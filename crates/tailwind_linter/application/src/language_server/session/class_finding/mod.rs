use crate::record::finding::FindingRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassFinding {
    list_index: usize,
    finding: FindingRecord,
}

impl Layer for ClassFinding {
    type Layer = ApplicationLayer;
}

impl ClassFinding {
    pub fn list_index(&self) -> usize {
        self.list_index
    }

    pub fn finding(&self) -> &FindingRecord {
        &self.finding
    }
}

impl From<(usize, FindingRecord)> for ClassFinding {
    fn from((list_index, finding): (usize, FindingRecord)) -> Self {
        Self {
            list_index,
            finding,
        }
    }
}
