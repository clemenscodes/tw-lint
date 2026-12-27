use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockPattern {
    container_expression: String,
    class_expression: String,
}

impl Layer for BlockPattern {
    type Layer = DomainLayer;
}

impl ValueObject for BlockPattern {}

impl BlockPattern {
    pub(crate) fn container_expression(&self) -> &str {
        &self.container_expression
    }

    pub(crate) fn class_expression(&self) -> &str {
        &self.class_expression
    }
}

impl From<(String, String)> for BlockPattern {
    fn from((container_expression, class_expression): (String, String)) -> Self {
        Self {
            container_expression,
            class_expression,
        }
    }
}
