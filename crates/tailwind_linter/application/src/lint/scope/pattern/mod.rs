use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockPattern {
    container_expression: String,
    class_expression: String,
}

impl Layer for BlockPattern {
    type Layer = ApplicationLayer;
}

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
