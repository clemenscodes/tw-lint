use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use lsp_types::{Diagnostic, DiagnosticSeverity, NumberOrString};
use std::fmt;
use tailwind_linter_application::language_server::session::class_finding::ClassFinding;
use tailwind_linter_application::record::class_list::ClassListRecord;
use tailwind_linter_application::record::finding::FindingRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ClassDocument {
    text: String,
    marker: String,
}

impl Layer for ClassDocument {
    type Layer = InfrastructureLayer;
}

impl From<(&[ClassListRecord], i32)> for ClassDocument {
    fn from((class_lists, class_document_version): (&[ClassListRecord], i32)) -> Self {
        let marker = format!("twlint-{class_document_version}");
        let lines: Vec<String> = class_lists
            .iter()
            .map(|class_list| format!("{}{class_list}\"></div>", Self::LINE_START))
            .chain([format!("<style> @tailwind {marker};</style>")])
            .collect();
        let text = lines.join("\n");
        Self { text, marker }
    }
}

impl fmt::Display for ClassDocument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

impl ClassDocument {
    const LINE_START: &str = "<div class=\"";
    const SUGGESTION_CODE: &str = "suggestCanonicalClasses";
    const SUGGESTION_SEPARATOR: &str = "can be written as `";

    pub(crate) fn matches_marker(&self, diagnostic: &Diagnostic) -> bool {
        let marker_statement = format!("'{}'", self.marker);
        diagnostic.message.starts_with(&marker_statement)
    }

    pub(crate) fn translate_diagnostics(
        &self,
        mut diagnostics: Vec<Diagnostic>,
    ) -> Vec<ClassFinding> {
        diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);
        diagnostics
            .into_iter()
            .filter(|diagnostic| !self.matches_marker(diagnostic))
            .filter_map(|diagnostic| {
                let line = diagnostic.range.start.line;
                let list_index = usize::try_from(line).unwrap_or(usize::MAX);
                Self::maybe_finding(diagnostic)
                    .map(|finding| ClassFinding::from((list_index, finding)))
            })
            .collect()
    }

    fn maybe_finding(diagnostic: Diagnostic) -> Option<FindingRecord> {
        let suggestion_code = NumberOrString::String(String::from(Self::SUGGESTION_CODE));
        if diagnostic.code == Some(suggestion_code) {
            Self::maybe_suggestion(diagnostic)
        } else if diagnostic.severity <= Some(DiagnosticSeverity::WARNING) {
            Self::maybe_conflict(&diagnostic.message)
        } else {
            None
        }
    }

    fn maybe_suggestion(diagnostic: Diagnostic) -> Option<FindingRecord> {
        let Diagnostic { range, message, .. } = diagnostic;
        let characters = [range.start, range.end]
            .map(|position| Self::compute_list_character(position.character));
        message
            .split_once(Self::SUGGESTION_SEPARATOR)
            .and_then(|(_, text)| text.rsplit_once('`'))
            .map(|(text, _)| {
                let [start_character, end_character] = characters;
                FindingRecord::Suggestion {
                    statement: message.clone(),
                    start_character,
                    end_character,
                    text: String::from(text),
                }
            })
    }

    fn maybe_conflict(statement: &str) -> Option<FindingRecord> {
        let mut class_texts = statement.split('\'').skip(1).step_by(2).map(String::from);
        class_texts
            .next()
            .zip(class_texts.next())
            .map(|(left_class, right_class)| FindingRecord::Conflict {
                left_class,
                right_class,
            })
    }

    fn compute_list_character(character: u32) -> usize {
        usize::try_from(character)
            .unwrap_or(usize::MAX)
            .saturating_sub(Self::LINE_START.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lsp_types::{Position, Range};
    use tailwind_linter_application::record::class_list::tests::fixture::class_list_record_factory;

    mod fixture {
        use super::*;

        pub(super) fn diagnostic_factory(line: u32, message: &str) -> Diagnostic {
            Diagnostic {
                range: Range::new(Position::new(line, 17), Position::new(line, 25)),
                severity: Some(DiagnosticSeverity::WARNING),
                message: String::from(message),
                ..Diagnostic::default()
            }
        }

        pub(super) fn suggestion_diagnostic_factory(line: u32, message: &str) -> Diagnostic {
            let code = String::from(ClassDocument::SUGGESTION_CODE);
            Diagnostic {
                code: Some(NumberOrString::String(code)),
                ..diagnostic_factory(line, message)
            }
        }
    }

    #[test]
    fn every_class_list_is_a_line_of_the_document() {
        let class_lists = [
            class_list_record_factory("flex gap-2"),
            class_list_record_factory("block"),
        ];

        let class_document = ClassDocument::from((&class_lists[..], 3));

        let expectation = concat!(
            "<div class=\"flex gap-2\"></div>\n",
            "<div class=\"block\"></div>\n",
            "<style> @tailwind twlint-3;</style>",
        );
        assert_eq!(class_document.to_string(), expectation);
    }

    #[test]
    fn diagnostics_become_findings_in_the_order_of_their_lists() {
        let suggestion_statement = "The class `w-[100%]` can be written as `w-full`";
        let conflict_statement = "'block' applies the same CSS properties as 'flex'.";
        let diagnostics = vec![
            fixture::diagnostic_factory(1, conflict_statement),
            fixture::suggestion_diagnostic_factory(0, suggestion_statement),
            fixture::diagnostic_factory(2, "'twlint-3' is not a valid value. Did you mean 'base'?"),
        ];
        let class_document = ClassDocument::from((&[][..], 3));

        let class_findings = class_document.translate_diagnostics(diagnostics);

        let suggestion = FindingRecord::Suggestion {
            statement: String::from(suggestion_statement),
            start_character: 5,
            end_character: 13,
            text: String::from("w-full"),
        };
        let conflict = FindingRecord::Conflict {
            left_class: String::from("block"),
            right_class: String::from("flex"),
        };
        let expectation = [
            ClassFinding::from((0, suggestion)),
            ClassFinding::from((1, conflict)),
        ];
        assert_eq!(class_findings, expectation);
    }

    #[test]
    fn a_diagnostic_that_names_no_classes_is_no_finding() {
        let diagnostics = vec![
            fixture::diagnostic_factory(0, "a statement"),
            fixture::suggestion_diagnostic_factory(0, "a statement"),
            Diagnostic {
                severity: Some(DiagnosticSeverity::HINT),
                ..fixture::diagnostic_factory(0, "'block' and 'flex'")
            },
        ];
        let class_document = ClassDocument::from((&[][..], 3));

        let class_findings = class_document.translate_diagnostics(diagnostics);

        assert!(class_findings.is_empty());
    }
}
