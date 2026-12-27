mod record;

use crate::document::record::FindingRecord;
use crate::revision::Revision;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use tailwind_linter_application::finding_cache::index::FindingIndex;
use tailwind_linter_core_class::Class;
use tailwind_linter_core_finding::Finding;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct CacheDocument {
    revision: String,
    list_findings: Vec<(Vec<String>, Vec<FindingRecord>)>,
}

impl Layer for CacheDocument {
    type Layer = InfrastructureLayer;
}

impl From<(&Revision, &FindingIndex)> for CacheDocument {
    fn from((revision, findings): (&Revision, &FindingIndex)) -> Self {
        let list_findings = findings
            .list_findings()
            .iter()
            .map(|(class_list, findings)| {
                let class_texts = class_list.classes().iter().map(Class::to_string);
                let finding_records = findings.iter().map(FindingRecord::from);
                (class_texts.collect(), finding_records.collect())
            })
            .collect();
        Self {
            revision: revision.to_string(),
            list_findings,
        }
    }
}

impl CacheDocument {
    pub(crate) fn select_findings(self, revision: &Revision) -> FindingIndex {
        if self.revision != revision.to_string() {
            return FindingIndex::default();
        }
        self.list_findings
            .into_iter()
            .map(|(class_texts, finding_records)| {
                let class_list = class_texts.into_iter().map(Class::from).collect();
                let findings = finding_records.into_iter().map(Finding::from).collect();
                (class_list, findings)
            })
            .collect()
    }
}
