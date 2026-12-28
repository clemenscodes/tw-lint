pub mod indentation;

mod region;

use crate::rewrite::BlockRewrite;
use crate::source_text::indentation::Indentation;
use crate::source_text::region::Region;
use crate::span::BlockSpan;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Reverse;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SourceText {
    text: String,
}

impl Layer for SourceText {
    type Layer = DomainLayer;
}

impl ValueObject for SourceText {}

impl SourceText {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn rewrite_blocks(&self, block_rewrites: &[BlockRewrite]) -> Self {
        let mut text = self.text.clone();
        let mut descending_rewrites: Vec<&BlockRewrite> = block_rewrites.iter().collect();
        descending_rewrites.sort_by_key(|block_rewrite| Reverse(block_rewrite.span()));
        for block_rewrite in descending_rewrites {
            text.replace_range(block_rewrite.span().offsets(), block_rewrite.text());
        }
        Self { text }
    }

    pub fn select_text(&self, block_span: BlockSpan) -> &str {
        &self.text[block_span.offsets()]
    }

    pub fn mask_comments(&self) -> Self {
        let bytes = self.text.as_bytes();
        let mut masked_bytes = Vec::with_capacity(bytes.len());
        let mut region = Region::default();
        while let Some(byte) = bytes.get(masked_bytes.len()) {
            let delimiter = bytes.get(masked_bytes.len()..masked_bytes.len() + 2);
            let delimiter_region = region.compute_delimiter_region(delimiter.unwrap_or_default());
            if delimiter_region == region {
                masked_bytes.push(region.mask_byte(*byte));
                region = region.compute_next_region(*byte);
            } else {
                masked_bytes.extend_from_slice(b"  ");
                region = delimiter_region;
            }
        }
        let text = String::from_utf8_lossy(&masked_bytes).into_owned();
        Self { text }
    }

    pub fn maybe_block_span(&self, start_offset: usize) -> Option<BlockSpan> {
        let mut depth: usize = 1;
        let mut region = Region::default();
        for (offset, byte) in self.text.bytes().enumerate().skip(start_offset) {
            depth = match (region, byte) {
                (Region::Code, b'[') => depth + 1,
                (Region::Code, b']') => depth - 1,
                _ => depth,
            };
            if depth == 0 {
                return Some(BlockSpan::from(start_offset..offset));
            }
            region = region.compute_next_region(byte);
        }
        None
    }

    pub(crate) fn count_line_breaks(&self, end_offset: usize) -> usize {
        self.text[..end_offset].matches('\n').count()
    }

    pub(crate) fn compose_indentation(&self, offset: usize) -> Indentation {
        let mut lines = self.text[..offset].rsplit('\n');
        let line = lines.next().unwrap_or_default();
        Indentation::from(line)
    }
}

impl From<String> for SourceText {
    fn from(text: String) -> Self {
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_mask_blanks_comments_and_preserves_every_offset() {
        let text = "a // ä\nb /* c /* d\n */ e */ f /";
        let source_text = SourceText::from(String::from(text));

        let masked_text = source_text.mask_comments();

        let expectation = "a      \nb          \n         f /";
        assert_eq!(masked_text.text(), expectation);
        assert_eq!(masked_text.text().len(), text.len());
    }

    #[test]
    fn a_comment_delimiter_inside_a_literal_opens_no_comment() {
        let text = r#""a \" // b" /**/ c"#;
        let source_text = SourceText::from(String::from(text));

        let masked_text = source_text.mask_comments();

        assert_eq!(masked_text.text(), r#""a \" // b"      c"#);
    }

    #[test]
    fn the_closing_bracket_balances_the_opening_one() {
        let source_text = SourceText::from(String::from(r#"[a[0], "]\"]"] b"#));

        let block_span = source_text.maybe_block_span(1).unwrap();

        assert_eq!(block_span, BlockSpan::from(1..13));
        assert_eq!(source_text.select_text(block_span), r#"a[0], "]\"]""#);
        assert_eq!(source_text.maybe_block_span(14), None);
    }

    #[test]
    fn the_indentation_of_an_offset_is_that_of_its_line() {
        let source_text = SourceText::from(String::from("a\n  b c"));

        let indentation = source_text.compose_indentation(6);

        assert_eq!(indentation.to_string(), "  ");
        assert_eq!(source_text.count_line_breaks(6), 1);
    }

    #[test]
    fn rewrites_never_move_each_other() {
        let source_text = SourceText::from(String::from("a b c"));
        let block_rewrites = [
            BlockRewrite::from((BlockSpan::from(0..1), String::from("long"))),
            BlockRewrite::from((BlockSpan::from(4..5), String::from("text"))),
        ];

        let next_text = source_text.rewrite_blocks(&block_rewrites);

        assert_eq!(next_text.text(), "long b text");
    }
}
