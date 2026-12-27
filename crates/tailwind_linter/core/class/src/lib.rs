pub mod list;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Class {
    text: String,
}

impl Layer for Class {
    type Layer = DomainLayer;
}

impl ValueObject for Class {}

impl From<String> for Class {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for Class {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_reads_as_its_text() {
        let text = String::from("mobile:**:[[role=button]]:touch-manipulation");

        let class = Class::from(text.clone());

        assert_eq!(class.to_string(), text);
    }
}
