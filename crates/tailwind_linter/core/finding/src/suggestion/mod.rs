use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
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

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::suggestion::Suggestion;
        use tailwind_linter_core_class::list::replacement::Replacement;

        pub fn suggestion_factory() -> Suggestion {
            let replacement = Replacement::from((0..8, String::from("w-full")));
            let statement = String::from("The class `w-[100%]` can be written as `w-full`");
            Suggestion::from((statement, replacement))
        }
    }

    #[test]
    fn a_suggestion_yields_its_statement_and_its_replacement() {
        let replacement = Replacement::from((0..8, String::from("w-full")));

        let suggestion = fixture::suggestion_factory();

        let expectation = "The class `w-[100%]` can be written as `w-full`";
        assert_eq!(suggestion.statement(), expectation);
        assert_eq!(suggestion.replacement(), &replacement);
    }
}
