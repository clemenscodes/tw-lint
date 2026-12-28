use crate::expression_compiler::ExpressionCompiler;
use crate::expression_compiler::expression::Expression;
use crate::lint::scope::pattern::BlockPattern;
use crate::linter::error::{LinterError, LinterPortsError};
use crate::linter::ports::LinterPorts;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use tailwind_linter_core_block::Block;
use tailwind_linter_core_block::source_text::SourceText;
use tailwind_linter_core_class::Class;
use tailwind_linter_core_class::list::ClassList;

pub(crate) type PortsExpression<LinterPortsType> = <<LinterPortsType as LinterPorts>::ExpressionCompiler as ExpressionCompiler>::Expression;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct BlockScanner<ExpressionType> {
    container_expression: ExpressionType,
    class_expression: ExpressionType,
}

impl<ExpressionType> Layer for BlockScanner<ExpressionType> {
    type Layer = ApplicationLayer;
}

impl<ExpressionType> From<(ExpressionType, ExpressionType)> for BlockScanner<ExpressionType> {
    fn from((container_expression, class_expression): (ExpressionType, ExpressionType)) -> Self {
        Self {
            container_expression,
            class_expression,
        }
    }
}

impl<ExpressionType: Expression> BlockScanner<ExpressionType> {
    pub(crate) fn try_compile_pattern<LinterPortsType>(
        linter_ports: &LinterPortsType,
        block_pattern: &BlockPattern,
    ) -> Result<Self, LinterPortsError<LinterPortsType>>
    where
        LinterPortsType: LinterPorts,
        LinterPortsType::ExpressionCompiler: ExpressionCompiler<Expression = ExpressionType>,
    {
        let expression_compiler = linter_ports.expression_compiler();
        let container_expression = expression_compiler
            .try_compile_expression(block_pattern.container_expression())
            .map_err(|error| LinterError::ContainerExpression { error })?;
        expression_compiler
            .try_compile_expression(block_pattern.class_expression())
            .map(|class_expression| Self::from((container_expression, class_expression)))
            .map_err(|error| LinterError::ClassExpression { error })
    }

    pub(crate) fn scan_blocks(&self, source_text: &SourceText) -> Vec<Block> {
        let masked_text = source_text.mask_comments();
        self.container_expression
            .list_matches(masked_text.text())
            .into_iter()
            .filter_map(|container| {
                let block_span = masked_text.maybe_block_span(container.end)?;
                let class_list = self.scan_classes(masked_text.select_text(block_span));
                Some(Block::from((
                    source_text,
                    container.start,
                    block_span,
                    class_list,
                )))
            })
            .filter(|block| !block.class_list().classes().is_empty())
            .collect()
    }

    fn scan_classes(&self, text: &str) -> ClassList {
        self.class_expression
            .list_groups(text)
            .into_iter()
            .map(Class::from)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expression_compiler::expression::tests::FixtureExpression;

    mod helper {
        use super::*;

        pub(super) fn scan_text(text: &str) -> Vec<Block> {
            let expressions = ["tw![", "\""].map(FixtureExpression::from);
            let block_scanner = BlockScanner::from(<(_, _)>::from(expressions));
            block_scanner.scan_blocks(&SourceText::from(String::from(text)))
        }

        pub(super) fn scan_class_texts(text: &str) -> Vec<String> {
            scan_text(text)
                .iter()
                .map(|block| block.class_list().to_string())
                .collect()
        }
    }

    #[test]
    fn every_block_yields_its_classes_and_its_line() {
        let text = "a: tw![\"flex\"],\nb: tw![\"grid\", \"[&_x]:block\"]";

        let blocks = helper::scan_text(text);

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
}
