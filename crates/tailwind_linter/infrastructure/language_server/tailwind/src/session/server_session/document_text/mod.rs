use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use lsp_types::{Position, TextEdit};
use std::cmp::Reverse;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct DocumentText {
    text: String,
}

impl Layer for DocumentText {
    type Layer = InfrastructureLayer;
}

impl From<&str> for DocumentText {
    fn from(text: &str) -> Self {
        Self {
            text: String::from(text),
        }
    }
}

impl DocumentText {
    pub(crate) fn rewrite_text(&self, mut text_edits: Vec<TextEdit>) -> String {
        text_edits.sort_by_key(|text_edit| Reverse(text_edit.range.start));
        let mut text = self.text.clone();
        for text_edit in text_edits {
            let start_offset = self.compute_offset(text_edit.range.start);
            let end_offset = self.compute_offset(text_edit.range.end);
            text.replace_range(start_offset..end_offset, &text_edit.new_text);
        }
        text
    }

    fn compute_offset(&self, position: Position) -> usize {
        let [line, character] = [position.line, position.character]
            .map(|coordinate| usize::try_from(coordinate).unwrap_or(usize::MAX));
        let line_offset: usize = self
            .text
            .split_inclusive('\n')
            .take(line)
            .map(str::len)
            .sum();
        let mut unit_count = 0;
        let character_offset: usize = self.text[line_offset..]
            .chars()
            .take_while(|text_character| {
                let precedence = unit_count < character && *text_character != '\n';
                unit_count += text_character.len_utf16();
                precedence
            })
            .map(char::len_utf8)
            .sum();
        line_offset + character_offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lsp_types::Range;

    mod helper {
        use super::*;

        pub(super) fn text_edit_factory(line: u32, characters: [u32; 2], text: &str) -> TextEdit {
            let [start_position, end_position] = characters
                .map(|character| Position::new(line, character));
            let range = Range::new(start_position, end_position);
            TextEdit::new(range, String::from(text))
        }
    }

    #[test]
    fn edits_on_one_line_never_move_each_other() {
        let document_text = DocumentText::from("a\ntw![\"w-[100%]\", \"h-[100%]\"]\n");
        let text_edits = vec![
            helper::text_edit_factory(1, [5, 13], "w-full"),
            helper::text_edit_factory(1, [17, 25], "h-full"),
        ];

        let text = document_text.rewrite_text(text_edits);

        assert_eq!(text, "a\ntw![\"w-full\", \"h-full\"]\n");
    }

    #[test]
    fn a_character_counts_its_utf_16_units() {
        let document_text = DocumentText::from("ä😀 b\nc");
        let text_edits = vec![helper::text_edit_factory(0, [4, 5], "d")];

        let text = document_text.rewrite_text(text_edits);

        assert_eq!(text, "ä😀 d\nc");
    }

    #[test]
    fn a_position_past_the_end_is_the_end() {
        let document_text = DocumentText::from("a\nb");
        let text_edits = vec![
            helper::text_edit_factory(0, [9, 9], "c"),
            helper::text_edit_factory(7, [0, 4], "d"),
        ];

        let text = document_text.rewrite_text(text_edits);

        assert_eq!(text, "ac\nbd");
    }
}
