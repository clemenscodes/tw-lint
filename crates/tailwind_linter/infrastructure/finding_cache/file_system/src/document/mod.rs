mod entry;

use crate::document::entry::FindingEntry;
use crate::revision::Revision;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use tailwind_linter_application::finding_cache::index::FindingIndex;
use tailwind_linter_application::record::finding::FindingRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct CacheDocument {
    revision: String,
    list_findings: Vec<(Vec<String>, Vec<FindingEntry>)>,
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
                let finding_entries = findings.iter().cloned().map(FindingEntry::from);
                (class_list.class_texts().to_vec(), finding_entries.collect())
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
            .map(|(class_texts, finding_entries)| {
                let class_list = class_texts.into_iter().collect();
                let findings = finding_entries
                    .into_iter()
                    .map(FindingRecord::from)
                    .collect();
                (class_list, findings)
            })
            .collect()
    }
}
