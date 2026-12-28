use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Indentation {
    text: String,
}

impl Layer for Indentation {
    type Layer = DomainLayer;
}

impl ValueObject for Indentation {}

impl From<&str> for Indentation {
    fn from(line: &str) -> Self {
        let text = line
            .chars()
            .take_while(|character| matches!(character, ' ' | '\t'))
            .collect();
        Self { text }
    }
}

impl fmt::Display for Indentation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_indentation_of_a_line_is_its_blanks_before_the_first_word() {
        let line = " \t base: x";

        let indentation = Indentation::from(line);

        assert_eq!(indentation.to_string(), " \t ");
    }
}
