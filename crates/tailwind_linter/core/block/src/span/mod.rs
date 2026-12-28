use core::ops::Range;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BlockSpan {
    start_offset: usize,
    end_offset: usize,
}

impl Layer for BlockSpan {
    type Layer = DomainLayer;
}

impl ValueObject for BlockSpan {}

impl BlockSpan {
    pub fn start_offset(&self) -> usize {
        self.start_offset
    }

    pub(crate) fn offsets(&self) -> Range<usize> {
        self.start_offset..self.end_offset
    }
}

impl From<Range<usize>> for BlockSpan {
    fn from(offsets: Range<usize>) -> Self {
        Self {
            start_offset: offsets.start,
            end_offset: offsets.end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_yields_its_offsets() {
        let offsets = 4..12;

        let block_span = BlockSpan::from(offsets.clone());

        assert_eq!(block_span.start_offset(), 4);
        assert_eq!(block_span.offsets(), offsets);
    }
}
