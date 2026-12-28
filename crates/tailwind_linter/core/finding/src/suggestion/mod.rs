use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use tailwind_linter_core_class::list::replacement::Replacement;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Suggestion {
    statement: String,
    replacement: Replacement,
}

impl Layer for Suggestion {
    type Layer = DomainLayer;
}

impl ValueObject for Suggestion {}

impl Suggestion {
    pub fn statement(&self) -> &str {
        &self.statement
    }

    pub fn replacement(&self) -> &Replacement {
        &self.replacement
    }
}

impl From<(String, Replacement)> for Suggestion {
    fn from((statement, replacement): (String, Replacement)) -> Self {
        Self {
            statement,
            replacement,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suggestion_yields_its_statement_and_its_replacement() {
        let statement = "The class `w-[100%]` can be written as `w-full`";
        let replacement = Replacement::from((0..8, String::from("w-full")));

        let suggestion = Suggestion::from((String::from(statement), replacement.clone()));

        assert_eq!(suggestion.statement(), statement);
        assert_eq!(suggestion.replacement(), &replacement);
    }
}
