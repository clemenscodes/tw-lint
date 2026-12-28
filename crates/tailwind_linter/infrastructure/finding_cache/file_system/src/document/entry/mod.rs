use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use tailwind_linter_application::record::finding::FindingRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FindingEntry {
    Suggestion {
        statement: String,
        start_character: usize,
        end_character: usize,
        text: String,
    },
    Conflict {
        left_class: String,
        right_class: String,
    },
}

impl Layer for FindingEntry {
    type Layer = InfrastructureLayer;
}

impl From<FindingRecord> for FindingEntry {
    fn from(finding_record: FindingRecord) -> Self {
        match finding_record {
            FindingRecord::Suggestion {
                statement,
                start_character,
                end_character,
                text,
            } => Self::Suggestion {
                statement,
                start_character,
                end_character,
                text,
            },
            FindingRecord::Conflict {
                left_class,
                right_class,
            } => Self::Conflict {
                left_class,
                right_class,
            },
        }
    }
}

impl From<FindingEntry> for FindingRecord {
    fn from(finding_entry: FindingEntry) -> Self {
        match finding_entry {
            FindingEntry::Suggestion {
                statement,
                start_character,
                end_character,
                text,
            } => Self::Suggestion {
                statement,
                start_character,
                end_character,
                text,
            },
            FindingEntry::Conflict {
                left_class,
                right_class,
            } => Self::Conflict {
                left_class,
                right_class,
            },
        }
    }
}
