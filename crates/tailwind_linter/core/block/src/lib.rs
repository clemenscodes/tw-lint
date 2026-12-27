pub mod pattern;
pub mod rewrite;
pub mod scanner;
pub mod source_text;
pub mod span;

use crate::rewrite::BlockRewrite;
use crate::source_text::indentation::Indentation;
use crate::span::BlockSpan;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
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

#[cfg(test)]
mod tests {
    use crate::scanner::tests::fixture::scanner_factory;
    use crate::source_text::SourceText;

    #[test]
    fn a_rewrite_gives_every_class_a_line_of_its_own() {
        let source_text = SourceText::from(String::from("    base: tw![\"flex\", \"gap-2\"],"));
        let blocks = scanner_factory().scan_blocks(&source_text);

        let block_rewrite = blocks[0].compose_rewrite(blocks[0].class_list());

        let expectation = "\n        \"flex\",\n        \"gap-2\",\n    ";
        assert_eq!(block_rewrite.text(), expectation);
        assert_eq!(block_rewrite.span(), blocks[0].span());
        assert_eq!(blocks[0].text(), r#""flex", "gap-2""#);
    }
}
