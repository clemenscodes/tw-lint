use domain_driven_design_application::port::DrivenPort;
use std::ops::Range;

pub trait Expression: DrivenPort {
    fn list_matches(&self, text: &str) -> Vec<Range<usize>>;

    fn list_groups(&self, text: &str) -> Vec<String>;
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
    use domain_driven_design_application::port::Port;

    #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub(crate) struct FixtureExpression {
        text: String,
    }

    impl From<&str> for FixtureExpression {
        fn from(text: &str) -> Self {
            let text = String::from(text);
            Self { text }
        }
    }

    impl Layer for FixtureExpression {
        type Layer = InfrastructureLayer;
    }

    impl Adapter for FixtureExpression {}

    impl Port for FixtureExpression {}

    impl DrivenPort for FixtureExpression {}

    impl Expression for FixtureExpression {
        fn list_matches(&self, text: &str) -> Vec<Range<usize>> {
            text.match_indices(&self.text)
                .map(|(start_offset, _)| start_offset..start_offset + self.text.len())
                .collect()
        }

        fn list_groups(&self, text: &str) -> Vec<String> {
            text.split(&self.text)
                .skip(1)
                .step_by(2)
                .map(String::from)
                .collect()
        }
    }
}
