use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) enum Region {
    #[default]
    Code,
    Literal,
    LiteralEscape,
    LineComment,
    BlockComment {
        depth: usize,
    },
}

impl Layer for Region {
    type Layer = DomainLayer;
}

impl ValueObject for Region {}

impl Region {
    pub(crate) fn compute_next_region(&self, byte: u8) -> Self {
        match (self, byte) {
            (Self::Code, b'"') | (Self::LiteralEscape, _) => Self::Literal,
            (Self::Literal, b'\\') => Self::LiteralEscape,
            (Self::Literal, b'"') | (Self::LineComment, b'\n') => Self::Code,
            (region, _) => *region,
        }
    }

    pub(crate) fn compute_delimiter_region(&self, delimiter: &[u8]) -> Self {
        match (self, delimiter) {
            (Self::Code, b"//") => Self::LineComment,
            (Self::Code, b"/*") => Self::BlockComment { depth: 1 },
            (Self::BlockComment { depth }, b"/*") => Self::BlockComment { depth: depth + 1 },
            (Self::BlockComment { depth: 1 }, b"*/") => Self::Code,
            (Self::BlockComment { depth }, b"*/") => Self::BlockComment { depth: depth - 1 },
            (region, _) => *region,
        }
    }

    pub(crate) fn mask_byte(&self, byte: u8) -> u8 {
        match (self, byte) {
            (Self::LineComment | Self::BlockComment { .. }, b'\n') => byte,
            (Self::LineComment | Self::BlockComment { .. }, _) => b' ',
            (Self::Code | Self::Literal | Self::LiteralEscape, _) => byte,
        }
    }
}
