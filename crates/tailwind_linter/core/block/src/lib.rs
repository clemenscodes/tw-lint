#![no_std]

extern crate alloc;

pub mod rewrite;
pub mod source_text;
pub mod span;

use crate::rewrite::BlockRewrite;
use crate::source_text::SourceText;
use crate::source_text::indentation::Indentation;
use crate::span::BlockSpan;
use alloc::format;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use tailwind_linter_core_class::list::ClassList;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Block {
    line: usize,
    span: BlockSpan,
    text: String,
    indentation: Indentation,
    class_list: ClassList,
}

impl Layer for Block {
    type Layer = DomainLayer;
}

impl ValueObject for Block {}

impl Block {
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn span(&self) -> BlockSpan {
        self.span
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn class_list(&self) -> &ClassList {
        &self.class_list
    }

    pub fn compose_rewrite(&self, class_list: &ClassList) -> BlockRewrite {
        let mut text = String::new();
        for class in class_list.classes() {
            text.push_str(&format!("\n{}    \"{class}\",", self.indentation));
        }
        text.push_str(&format!("\n{}", self.indentation));
        BlockRewrite::from((self.span, text))
    }
}

impl From<(&SourceText, usize, BlockSpan, ClassList)> for Block {
    fn from(
        (source_text, container_offset, span, class_list): (
            &SourceText,
            usize,
            BlockSpan,
            ClassList,
        ),
    ) -> Self {
        Self {
            line: source_text.count_line_breaks(container_offset) + 1,
            span,
            text: String::from(source_text.select_text(span)),
            indentation: source_text.compose_indentation(span.start_offset()),
            class_list,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rewrite_gives_every_class_a_line_of_its_own() {
        let text = "a\n    base: tw![\"flex\", \"gap-2\"],";
        let source_text = SourceText::from(String::from(text));
        let block_span = BlockSpan::from(16..31);
        let class_list = ClassList::from("flex gap-2");
        let block = Block::from((&source_text, 12, block_span, class_list.clone()));

        let block_rewrite = block.compose_rewrite(block.class_list());

        let expectation = "\n        \"flex\",\n        \"gap-2\",\n    ";
        assert_eq!(block_rewrite.text(), expectation);
        assert_eq!(block_rewrite.span(), block.span());
        assert_eq!(block.text(), r#""flex", "gap-2""#);
        assert_eq!(block.class_list(), &class_list);
        assert_eq!(block.line(), 2);
    }
}
