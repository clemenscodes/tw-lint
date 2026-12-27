mod error;

pub use error::BlockScannerError;

use crate::Block;
use crate::pattern::BlockPattern;
use crate::source_text::SourceText;
use crate::span::BlockSpan;
use domain_driven_design_core::domain::DomainService;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use regex::Regex;
use tailwind_linter_core_class::Class;
use tailwind_linter_core_class::list::ClassList;

#[derive(Clone, Debug)]
pub struct BlockScanner {
    container_regex: Regex,
    class_regex: Regex,
}

impl Layer for BlockScanner {
    type Layer = DomainLayer;
}

impl DomainService for BlockScanner {}

impl BlockScanner {
    pub fn scan_blocks(&self, source_text: &SourceText) -> Vec<Block> {
        let masked_text = source_text.mask_comments();
        self.container_regex
            .find_iter(masked_text.text())
            .filter_map(|container| {
                let start_offset = container.end();
                let end_offset = masked_text.maybe_closing_offset(start_offset)?;
                let offsets = start_offset..end_offset;
                let class_list = self.scan_classes(&masked_text.text()[offsets.clone()]);
                let block = Block {
                    line: masked_text.count_line_breaks(container.start()) + 1,
                    text: String::from(&source_text.text()[offsets.clone()]),
                    span: BlockSpan::from(offsets),
                    indentation: source_text.compose_indentation(start_offset),
                    class_list,
                };
                Some(block)
            })
            .filter(|block| !block.class_list().classes().is_empty())
            .collect()
    }

    fn scan_classes(&self, text: &str) -> ClassList {
        self.class_regex
            .captures_iter(text)
            .filter_map(|class_match| class_match.get(1))
            .map(|class_text| Class::from(String::from(class_text.as_str())))
            .collect()
    }
}

impl TryFrom<BlockPattern> for BlockScanner {
    type Error = BlockScannerError;

    fn try_from(block_pattern: BlockPattern) -> Result<Self, Self::Error> {
        let container_regex = Regex::new(block_pattern.container_expression())
            .map_err(|error| BlockScannerError::ContainerExpression { error })?;
        let class_regex = Regex::new(block_pattern.class_expression())
            .map_err(|error| BlockScannerError::ClassExpression { error })?;
        Ok(Self {
            container_regex,
            class_regex,
        })
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::pattern::BlockPattern;
        use crate::scanner::BlockScanner;

        pub fn scanner_factory() -> BlockScanner {
            let container_expression = String::from(r"tw!\s*\[");
            let class_expression = String::from(r#""([^"]*)""#);
            let block_pattern = BlockPattern::from((container_expression, class_expression));
            BlockScanner::try_from(block_pattern).unwrap()
        }
    }

    #[cfg(test)]
    mod helper {
        use super::*;

        pub(super) fn scan_class_texts(text: &str) -> Vec<String> {
            let source_text = SourceText::from(String::from(text));
            let blocks = fixture::scanner_factory().scan_blocks(&source_text);
            blocks
                .iter()
                .map(|block| block.class_list().to_string())
                .collect()
        }
    }

    #[test]
    fn every_block_yields_its_classes_and_its_line() {
        let text = "a: tw![\"flex\"],\nb: tw![\"grid\", \"[&_x]:block\"]";
        let source_text = SourceText::from(String::from(text));

        let blocks = fixture::scanner_factory().scan_blocks(&source_text);

        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].class_list().to_string(), "flex");
        assert_eq!(blocks[0].line(), 1);
        assert_eq!(blocks[1].class_list().to_string(), "grid [&_x]:block");
        assert_eq!(blocks[1].line(), 2);
    }

    #[test]
    fn brackets_inside_a_class_never_close_the_block() {
        let text = r#"tw!["mobile:**:[[role=button]]:touch-manipulation", "w-[26cqi]"];"#;

        let class_texts = helper::scan_class_texts(text);

        let expectation = "mobile:**:[[role=button]]:touch-manipulation w-[26cqi]";
        assert_eq!(class_texts, [expectation]);
    }

    #[test]
    fn quotes_and_brackets_inside_comments_are_no_classes() {
        let text = concat!(
            "tw![\n",
            "    \"mobile:pb-6\",\n",
            "    // labels run to \"Backspace\" ]\n",
            "    /* danger: a ] and a lone \" live here */\n",
            "    \"gap-2\",\n",
            "];"
        );

        let class_texts = helper::scan_class_texts(text);

        assert_eq!(class_texts, ["mobile:pb-6 gap-2"]);
    }

    #[test]
    fn a_container_inside_a_comment_is_no_block() {
        let text = "// let _ = tw![\"ghost\"];\nlet _ = tw![\"flex\"];";

        let class_texts = helper::scan_class_texts(text);

        assert_eq!(class_texts, ["flex"]);
    }

    #[test]
    fn a_container_without_a_class_or_without_an_end_is_no_block() {
        let text = "tw![]; tw![\"flex\"";

        let class_texts = helper::scan_class_texts(text);

        assert!(class_texts.is_empty());
    }

    #[test]
    fn an_invalid_container_expression_is_an_error() {
        let block_pattern = BlockPattern::from((String::from("("), String::from("x")));

        let outcome = BlockScanner::try_from(block_pattern);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("invalid --class-container regex: regex parse error"));
    }

    #[test]
    fn an_invalid_class_expression_is_an_error() {
        let block_pattern = BlockPattern::from((String::from("x"), String::from("(")));

        let outcome = BlockScanner::try_from(block_pattern);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("invalid --class-regex: regex parse error"));
    }
}
