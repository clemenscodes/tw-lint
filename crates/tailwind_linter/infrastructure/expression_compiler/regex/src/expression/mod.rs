use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use regex::Regex;
use std::ops::Range;
use tailwind_linter_application::expression_compiler::expression::Expression as ExpressionPort;

#[derive(Clone, Debug)]
pub struct Expression {
    regex: Regex,
}

impl Layer for Expression {
    type Layer = InfrastructureLayer;
}

impl Adapter for Expression {}

impl Port for Expression {}

impl DrivenPort for Expression {}

impl From<Regex> for Expression {
    fn from(regex: Regex) -> Self {
        Self { regex }
    }
}

impl ExpressionPort for Expression {
    fn list_matches(&self, text: &str) -> Vec<Range<usize>> {
        self.regex
            .find_iter(text)
            .map(|text_match| text_match.range())
            .collect()
    }

    fn list_groups(&self, text: &str) -> Vec<String> {
        self.regex
            .captures_iter(text)
            .filter_map(|text_match| text_match.get(1))
            .map(|group| String::from(group.as_str()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_yields_its_offsets() {
        let expression = Expression::from(Regex::new(r"tw!\s*\[").unwrap());

        let offsets = expression.list_matches("a: tw![], tw! []");

        assert_eq!(offsets, [3..7, 10..15]);
    }

    #[test]
    fn a_match_yields_its_first_group_where_it_has_one() {
        let expression = Expression::from(Regex::new(r#""([^"]*)"|a"#).unwrap());

        let groups = expression.list_groups(r#""flex", a, "gap-2""#);

        assert_eq!(groups, ["flex", "gap-2"]);
    }
}
