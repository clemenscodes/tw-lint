use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_class::Class;
use tailwind_linter_core_class::list::replacement::Replacement;
use tailwind_linter_core_finding::Finding;
use tailwind_linter_core_finding::conflict::Conflict;
use tailwind_linter_core_finding::suggestion::Suggestion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FindingRecord {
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
    type Layer = ApplicationLayer;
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
