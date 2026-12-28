use crate::language_server::session::class_finding::ClassFinding;
use crate::record::class_list::ClassListRecord;
use crate::record::finding::FindingRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeMap;
use std::ops::BitOr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct FindingIndex {
    list_findings: BTreeMap<ClassListRecord, Vec<FindingRecord>>,
}

impl Layer for FindingIndex {
    type Layer = ApplicationLayer;
}

impl FindingIndex {
    pub fn list_findings(&self) -> &BTreeMap<ClassListRecord, Vec<FindingRecord>> {
        &self.list_findings
    }

    pub(crate) fn select_lists(&self, class_lists: &[ClassListRecord]) -> Self {
        class_lists
            .iter()
            .filter_map(|class_list| {
                let findings = self.list_findings.get(class_list)?.clone();
                Some((class_list.clone(), findings))
            })
            .collect()
    }

    pub(crate) fn compose_class_findings(
        &self,
        class_lists: &[ClassListRecord],
    ) -> Vec<ClassFinding> {
        class_lists
            .iter()
            .enumerate()
            .flat_map(|(list_index, class_list)| {
                self.list_findings
                    .get(class_list)
                    .into_iter()
                    .flatten()
                    .map(move |finding| ClassFinding::from((list_index, finding.clone())))
            })
            .collect()
    }
}

impl From<(Vec<ClassListRecord>, Vec<ClassFinding>)> for FindingIndex {
    fn from((class_lists, class_findings): (Vec<ClassListRecord>, Vec<ClassFinding>)) -> Self {
        let mut list_findings = vec![Vec::new(); class_lists.len()];
        for class_finding in class_findings {
            if let Some(findings) = list_findings.get_mut(class_finding.list_index()) {
                findings.push(class_finding.finding().clone());
            }
        }
        class_lists.into_iter().zip(list_findings).collect()
    }
}

impl FromIterator<(ClassListRecord, Vec<FindingRecord>)> for FindingIndex {
    fn from_iter<Entries: IntoIterator<Item = (ClassListRecord, Vec<FindingRecord>)>>(
        entries: Entries,
    ) -> Self {
        let list_findings = BTreeMap::from_iter(entries);
        Self { list_findings }
    }
}

impl BitOr for FindingIndex {
    type Output = Self;

    fn bitor(mut self, further_index: Self) -> Self::Output {
        self.list_findings.extend(further_index.list_findings);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::class_list::tests::fixture::class_list_record_factory;

    #[test]
    fn the_findings_of_a_list_reach_every_equal_list() {
        let finding = FindingRecord::Conflict {
            left_class: String::from("block"),
            right_class: String::from("flex"),
        };
        let class_lists = ["block flex", "gap-2"]
            .map(class_list_record_factory)
            .to_vec();
        let class_findings = vec![
            ClassFinding::from((0, finding.clone())),
            ClassFinding::from((2, finding.clone())),
        ];
        let findings = FindingIndex::from((class_lists, class_findings));

        let next_findings = findings.compose_class_findings(
            &["block flex", "p-2", "block flex"].map(class_list_record_factory),
        );

        let expectation = [0, 2]
            .map(|list_index| ClassFinding::from((list_index, finding.clone())));
        assert_eq!(next_findings, expectation);
    }

    #[test]
    fn a_selection_contains_the_lists_of_the_index_alone() {
        let class_lists = ["block", "flex"].map(class_list_record_factory).to_vec();
        let findings = FindingIndex::from((class_lists, Vec::new()));

        let next_findings = findings
            .select_lists(&["flex", "gap-2"].map(class_list_record_factory));

        let expectation = FindingIndex::from_iter([(
            class_list_record_factory("flex"),
            Vec::new(),
        )]);
        assert_eq!(next_findings, expectation);
        assert_eq!(expectation | findings.clone(), findings);
        assert_eq!(findings.list_findings().len(), 2);
    }
}
