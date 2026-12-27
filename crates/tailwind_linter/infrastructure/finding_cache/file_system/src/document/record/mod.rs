use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use tailwind_linter_core_class::Class;
use tailwind_linter_core_class::list::replacement::Replacement;
use tailwind_linter_core_finding::Finding;
use tailwind_linter_core_finding::conflict::Conflict;
use tailwind_linter_core_finding::suggestion::Suggestion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FindingRecord {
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

impl Layer for FindingRecord {
    type Layer = InfrastructureLayer;
}

impl From<&Finding> for FindingRecord {
    fn from(finding: &Finding) -> Self {
        match finding {
            Finding::Suggestion { suggestion } => {
                let replacement = suggestion.replacement();
                Self::Suggestion {
                    statement: String::from(suggestion.statement()),
                    start_character: replacement.start_character(),
                    end_character: replacement.end_character(),
                    text: String::from(replacement.text()),
                }
            }
            Finding::Conflict { conflict } => Self::Conflict {
                left_class: conflict.left_class().to_string(),
                right_class: conflict.right_class().to_string(),
            },
        }
    }
}

impl From<FindingRecord> for Finding {
    fn from(finding_record: FindingRecord) -> Self {
        match finding_record {
            FindingRecord::Suggestion {
                statement,
                start_character,
                end_character,
                text,
            } => {
                let replacement = Replacement::from((start_character..end_character, text));
                let suggestion = Suggestion::from((statement, replacement));
                Self::Suggestion { suggestion }
            }
            FindingRecord::Conflict {
                left_class,
                right_class,
            } => {
                let classes = (Class::from(left_class), Class::from(right_class));
                let conflict = Conflict::from(classes);
                Self::Conflict { conflict }
            }
        }
    }
}
