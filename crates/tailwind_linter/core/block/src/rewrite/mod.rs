use crate::span::BlockSpan;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockRewrite {
    span: BlockSpan,
    text: String,
}

impl Layer for BlockRewrite {
    type Layer = DomainLayer;
}

impl ValueObject for BlockRewrite {}

impl BlockRewrite {
    pub fn span(&self) -> BlockSpan {
        self.span
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<(BlockSpan, String)> for BlockRewrite {
    fn from((span, text): (BlockSpan, String)) -> Self {
        Self { span, text }
    }
}
