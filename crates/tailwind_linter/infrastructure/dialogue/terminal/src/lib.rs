pub mod palette;

mod error;

pub use error::DialogueError;

use crate::palette::Palette;
use crate::palette::style::Style;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use std::cell::RefCell;
use std::error::Error;
use std::io::{BufRead, Write};
use tailwind_linter_application::dialogue::Dialogue as DialoguePort;
use tailwind_linter_application::dialogue::choice::Choice;
use tailwind_linter_application::dialogue::entry::Entry;
use tailwind_linter_application::dialogue::question::Question;

#[derive(Clone, Debug)]
pub struct Dialogue<InputType, OutputType> {
    input: RefCell<InputType>,
    output: RefCell<OutputType>,
    palette: Palette,
}

impl<InputType, OutputType> Layer for Dialogue<InputType, OutputType> {
    type Layer = InfrastructureLayer;
}

impl<InputType, OutputType> Adapter for Dialogue<InputType, OutputType> {}

impl<InputType, OutputType> Port for Dialogue<InputType, OutputType> {}

impl<InputType, OutputType> DrivenPort for Dialogue<InputType, OutputType> {}

impl<InputType, OutputType> From<(InputType, OutputType, Palette)>
    for Dialogue<InputType, OutputType>
{
    fn from((input, output, palette): (InputType, OutputType, Palette)) -> Self {
        Self {
            input: RefCell::new(input),
            output: RefCell::new(output),
            palette,
        }
    }
}

impl<InputType: BufRead, OutputType: Write> Dialogue<InputType, OutputType> {
    const PROMPT: &str = "  choice [1/2/s/q]: ";

    fn compose_entry_text(&self, entry: &Entry) -> String {
        let palette = self.palette;
        match entry {
            Entry::SourceHeading { source_path } => {
                let path_text = source_path.relative_path().display();
                format!("\n{}\n", palette.paint_text(Style::Emphasis, path_text))
            }
            Entry::Suggestion { line, statement } => {
                let label = palette.paint_text(Style::Caution, "fix");
                let line_text = palette.paint_text(Style::Detail, line);
                format!("  {label}  {line_text}  {statement}\n")
            }
            Entry::Conflict {
                line,
                left_class,
                right_class,
            } => {
                let label = palette.paint_text(Style::Danger, "conflict");
                let line_text = palette.paint_text(Style::Detail, line);
                format!("  {label}  {line_text}  {left_class}  ⟷  {right_class}\n")
            }
            Entry::Fix { line, statement } => {
                let label = palette.paint_text(Style::Caution, "fix");
                let line_text = palette.paint_text(Style::Detail, line);
                format!("  {label} {line_text}  {statement}\n")
            }
            Entry::DocumentFinding {
                source_path,
                document_finding,
            } => {
                let path_text = source_path.absolute_path().display();
                let position = document_finding.position();
                let statement = document_finding.statement();
                format!("{path_text}:{position}  {statement}\n")
            }
            Entry::CheckSummary {
                suggestion_count: 0,
                conflict_count: 0,
            } => format!("\n{}\n", palette.paint_text(Style::Emphasis, "✓ clean")),
            Entry::CheckSummary {
                suggestion_count,
                conflict_count,
            } => {
                let issue_text = format!("{} issues", suggestion_count + conflict_count);
                let issue_text = palette.paint_text(Style::Emphasis, issue_text);
                let suggestion_text = format!("{suggestion_count} fixable");
                let suggestion_text = palette.paint_text(Style::Caution, suggestion_text);
                let conflict_text = format!("{conflict_count} conflicts");
                let conflict_text = palette.paint_text(Style::Danger, conflict_text);
                format!("\n{issue_text}  {suggestion_text}  {conflict_text}\n")
            }
            Entry::FixSummary {
                fix_count,
                layout_count,
                conflict_count,
            } => {
                let conflict_text = format!("{conflict_count} conflicts left");
                let conflict_text = palette.paint_text(Style::Danger, conflict_text);
                let summary = format!(
                    "✓ {fix_count} fixed  {layout_count} reformatted  {conflict_text}"
                );
                let emphasis_code = palette.compute_style_code(Style::Emphasis);
                format!("\n{emphasis_code}{summary}\n")
            }
            Entry::ResolutionSummary { class_count: 0 } => {
                let summary = palette.paint_text(Style::Emphasis, "✓ no conflicts resolved");
                format!("{summary}\n")
            }
            Entry::ResolutionSummary { class_count } => {
                let summary = format!("✓ removed {class_count} class(es)");
                let summary = palette.paint_text(Style::Emphasis, summary);
                format!("\n{summary} across your choices\n")
            }
        }
    }

    fn compose_question_text(&self, question: &Question) -> String {
        let palette = self.palette;
        let path_text = question.source_path().relative_path().display();
        let heading = format!("{path_text}:{}", question.line());
        let heading = palette.paint_text(Style::Emphasis, heading);
        let left_label = palette.paint_text(Style::Caution, 1);
        let right_label = palette.paint_text(Style::Caution, 2);
        let left_class = question.left_class();
        let right_class = question.right_class();
        format!("{heading}\n    {left_label}  {left_class}\n    {right_label}  {right_class}\n")
    }

    fn try_write_text(&self, text: &str) -> Result<(), DialogueError> {
        let mut output = self.output.borrow_mut();
        output
            .write_all(text.as_bytes())
            .and_then(|()| output.flush())
            .map_err(|error| DialogueError::Output { error })
    }

    fn try_read_choice(&self) -> Result<Choice, DialogueError> {
        loop {
            self.try_write_text(Self::PROMPT)?;
            let mut line = String::new();
            let byte_count = self
                .input
                .borrow_mut()
                .read_line(&mut line)
                .map_err(|error| DialogueError::Input { error })?;
            match (byte_count, line.trim()) {
                (0, _) | (_, "q") => return Ok(Choice::DialogueEnd),
                (_, "1") => return Ok(Choice::LeftClass),
                (_, "2") => return Ok(Choice::RightClass),
                (_, "s" | "") => return Ok(Choice::Omission),
                (_, _) => {}
            }
        }
    }
}

impl<InputType: BufRead, OutputType: Write> DialoguePort for Dialogue<InputType, OutputType> {
    type DialogueError = DialogueError;

    fn try_record_entry(&self, entry: &Entry) -> Result<(), Self::DialogueError> {
        self.try_write_text(&self.compose_entry_text(entry))
    }

    fn try_record_error(&self, error: &dyn Error) -> Result<(), Self::DialogueError> {
        let label = self.palette.paint_text(Style::Caution, "warning");
        self.try_write_text(&format!("  {label}  {error}\n"))
    }

    fn try_choose_class(&self, question: &Question) -> Result<Choice, Self::DialogueError> {
        self.try_write_text(&self.compose_question_text(question))
            .and_then(|()| self.try_read_choice())
            .and_then(|choice| self.try_write_text("\n").map(|()| choice))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt;
    use std::io::Cursor;
    use tailwind_linter_application::language_server::document_finding::DocumentFinding;
    use tailwind_linter_application::language_server::document_finding::position::Position;
    use tailwind_linter_application::language_server::document_finding::severity::Severity;
    use tailwind_linter_application::source_tree::path::tests::fixture::source_path_factory;

    mod helper {
        use super::*;

        pub(super) fn format_entry(entry: &Entry, palette: Palette) -> String {
            let dialogue = Dialogue::from((Cursor::new(""), Vec::new(), palette));
            dialogue.try_record_entry(entry).unwrap();
            String::from_utf8(dialogue.output.into_inner()).unwrap()
        }

        pub(super) fn question_factory() -> Question {
            let classes = [String::from("block"), String::from("flex")];
            Question::from((source_path_factory("src/a.rs"), 6, classes))
        }

        pub(super) fn choose_class(input_text: &str) -> (Choice, String) {
            let input = Cursor::new(String::from(input_text));
            let dialogue = Dialogue::from((input, Vec::new(), Palette::Monochrome));
            let choice = dialogue.try_choose_class(&question_factory()).unwrap();
            let text = String::from_utf8(dialogue.output.into_inner()).unwrap();
            (choice, text)
        }
    }

    #[test]
    fn the_entries_of_a_check_read_as_a_report() {
        let entries = [
            Entry::SourceHeading {
                source_path: source_path_factory("src/a.rs"),
            },
            Entry::Suggestion {
                line: 3,
                statement: String::from("a statement"),
            },
            Entry::Conflict {
                line: 6,
                left_class: String::from("block"),
                right_class: String::from("flex"),
            },
            Entry::CheckSummary {
                suggestion_count: 1,
                conflict_count: 1,
            },
            Entry::CheckSummary {
                suggestion_count: 0,
                conflict_count: 0,
            },
        ];

        let texts = entries.map(|entry| helper::format_entry(&entry, Palette::Monochrome));

        assert_eq!(texts[0], "\nsrc/a.rs\n");
        assert_eq!(texts[1], "  fix  3  a statement\n");
        assert_eq!(texts[2], "  conflict  6  block  ⟷  flex\n");
        assert_eq!(texts[3], "\n2 issues  1 fixable  1 conflicts\n");
        assert_eq!(texts[4], "\n✓ clean\n");
    }

    #[test]
    fn an_error_without_an_end_reads_as_a_warning() {
        let dialogue = Dialogue::from((Cursor::new(""), Vec::new(), Palette::Monochrome));

        dialogue.try_record_error(&fmt::Error).unwrap();

        let text = String::from_utf8(dialogue.output.into_inner()).unwrap();
        assert_eq!(text, format!("  warning  {}\n", fmt::Error));
    }

    #[test]
    fn the_entries_of_a_fix_read_as_a_report() {
        let entries = [
            Entry::Fix {
                line: 3,
                statement: String::from("a statement"),
            },
            Entry::FixSummary {
                fix_count: 3,
                layout_count: 1,
                conflict_count: 8,
            },
        ];

        let texts = entries.map(|entry| helper::format_entry(&entry, Palette::Monochrome));

        assert_eq!(texts[0], "  fix 3  a statement\n");
        assert_eq!(texts[1], "\n✓ 3 fixed  1 reformatted  8 conflicts left\n");
    }

    #[test]
    fn a_document_finding_reads_as_its_path_its_position_and_its_statement() {
        let position = Position::from((3, 14));
        let statement = String::from("a statement");
        let entry = Entry::DocumentFinding {
            source_path: source_path_factory("src/a.rs"),
            document_finding: DocumentFinding::from((position, Severity::Violation, statement)),
        };

        let text = helper::format_entry(&entry, Palette::Monochrome);

        assert_eq!(text, "/root/src/a.rs:3:14  a statement\n");
    }

    #[test]
    fn the_summary_of_a_resolution_counts_the_removed_classes() {
        let entries = [0, 2].map(|class_count| Entry::ResolutionSummary { class_count });

        let texts = entries.map(|entry| helper::format_entry(&entry, Palette::Monochrome));

        assert_eq!(texts[0], "✓ no conflicts resolved\n");
        assert_eq!(texts[1], "\n✓ removed 2 class(es) across your choices\n");
    }

    #[test]
    fn a_palette_with_colors_paints_the_report() {
        let entry = Entry::FixSummary {
            fix_count: 3,
            layout_count: 1,
            conflict_count: 8,
        };

        let text = helper::format_entry(&entry, Palette::Color);

        let expectation = "\n\u{1b}[1m✓ 3 fixed  1 reformatted  \u{1b}[31m8 conflicts left\u{1b}[0m\n";
        assert_eq!(text, expectation);
    }

    #[test]
    fn every_answer_is_a_choice() {
        let inputs = ["1\n", "2\n", "s\n", "\n", "q\n", ""];

        let choices = inputs.map(|input_text| helper::choose_class(input_text).0);

        let expectation = [
            Choice::LeftClass,
            Choice::RightClass,
            Choice::Omission,
            Choice::Omission,
            Choice::DialogueEnd,
            Choice::DialogueEnd,
        ];
        assert_eq!(choices, expectation);
    }

    #[test]
    fn an_unknown_answer_repeats_the_prompt() {
        let input_text = "x\n1\n";

        let (choice, text) = helper::choose_class(input_text);

        let expectation = concat!(
            "src/a.rs:6\n",
            "    1  block\n",
            "    2  flex\n",
            "  choice [1/2/s/q]:   choice [1/2/s/q]: \n",
        );
        assert_eq!(text, expectation);
        assert_eq!(choice, Choice::LeftClass);
    }

    #[test]
    fn an_input_that_is_no_text_is_an_error() {
        let input = Cursor::new([0xff, b'\n']);
        let dialogue = Dialogue::from((input, Vec::new(), Palette::Monochrome));

        let outcome = dialogue.try_choose_class(&helper::question_factory());

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("reading the answer: "));
    }

    #[test]
    fn a_full_output_is_an_error() {
        let question = helper::question_factory();
        let question_size = "src/a.rs:6\n    1  block\n    2  flex\n".len();
        let prompt_size = Dialogue::<Cursor<&str>, Vec<u8>>::PROMPT.len();
        let output_sizes = [0, question_size, question_size + prompt_size];

        for output_size in output_sizes {
            let mut bytes = vec![0; output_size];
            let output = Cursor::new(bytes.as_mut_slice());
            let dialogue = Dialogue::from((Cursor::new("1\n"), output, Palette::Monochrome));

            let outcome = dialogue.try_choose_class(&question);

            let text = outcome.unwrap_err().to_string();
            assert!(text.starts_with("writing the report: "));
        }
    }
}
