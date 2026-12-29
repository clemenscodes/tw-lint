pub mod error;
pub mod ports;
pub mod verdict;

mod block_linter;
mod document_linter;

use crate::lint::Lint;
use crate::lint::scope::LintScope;
use crate::linter::block_linter::BlockLinter;
use crate::linter::document_linter::DocumentLinter;
use crate::linter::error::LinterPortsError;
use crate::linter::ports::LinterPorts;
use crate::linter::verdict::Verdict;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Linter<LinterPortsType> {
    linter_ports: LinterPortsType,
}

impl<LinterPortsType> Layer for Linter<LinterPortsType> {
    type Layer = ApplicationLayer;
}

impl<LinterPortsType> ApplicationService for Linter<LinterPortsType> {}

impl<LinterPortsType> From<LinterPortsType> for Linter<LinterPortsType> {
    fn from(linter_ports: LinterPortsType) -> Self {
        Self { linter_ports }
    }
}

impl<LinterPortsType: LinterPorts> SynchronousCommandHandler<Lint> for Linter<LinterPortsType> {
    type Outcome = Result<Verdict, LinterPortsError<LinterPortsType>>;

    fn dispatch_command(&self, lint: Lint) -> Self::Outcome {
        match lint.scope() {
            LintScope::Blocks { block_pattern } => {
                BlockLinter::try_from((&self.linter_ports, block_pattern))
                    .and_then(|block_linter| block_linter.try_lint_blocks(lint.mode()))
            }
            LintScope::Documents => {
                let document_linter = DocumentLinter::from(&self.linter_ports);
                document_linter.try_lint_documents(lint.mode())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::Dialogue;
    use crate::dialogue::choice::Choice;
    use crate::dialogue::entry::Entry;
    use crate::dialogue::question::Question;
    use crate::expression_compiler::ExpressionCompiler;
    use crate::expression_compiler::expression::tests::FixtureExpression;
    use crate::finding_cache::FindingCache;
    use crate::finding_cache::index::FindingIndex;
    use crate::language_server::LanguageServer;
    use crate::language_server::document_finding::DocumentFinding;
    use crate::language_server::document_finding::position::Position;
    use crate::language_server::document_finding::severity::Severity;
    use crate::language_server::session::Session;
    use crate::language_server::session::class_finding::ClassFinding;
    use crate::lint::mode::LintMode;
    use crate::lint::scope::pattern::BlockPattern;
    use crate::linter::error::LinterError;
    use crate::record::class_list::ClassListRecord;
    use crate::record::finding::FindingRecord;
    use crate::source_tree::SourceTree;
    use crate::source_tree::document::SourceDocument;
    use crate::source_tree::path::SourcePath;
    use crate::source_tree::path::tests::fixture::source_path_factory;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::port::{DrivenPort, Port};
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};
    use std::error::Error;
    use std::fmt;
    use std::path::PathBuf;
    use std::rc::Rc;

    const SURPLUS_CLASS: &str = "w-[100%]";

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct PortError;

    impl fmt::Display for PortError {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("the port has an error")
        }
    }

    impl core::error::Error for PortError {}

    #[derive(Clone, Debug)]
    struct FixtureAdapter {
        port_size: usize,
        port_index: Rc<RefCell<usize>>,
        documents: Rc<RefCell<BTreeMap<PathBuf, SourceDocument>>>,
        entries: Rc<RefCell<Vec<Entry>>>,
        questions: Rc<RefCell<Vec<Question>>>,
        choices: Rc<RefCell<Vec<Choice>>>,
        list_counts: Rc<RefCell<Vec<usize>>>,
        errors: Rc<RefCell<Vec<String>>>,
        finding_size: usize,
        finding_index: Rc<RefCell<usize>>,
        findings: Rc<RefCell<FindingIndex>>,
    }

    impl Layer for FixtureAdapter {
        type Layer = domain_driven_design_application::layer::InfrastructureLayer;
    }

    impl Adapter for FixtureAdapter {}

    impl Port for FixtureAdapter {}

    impl DrivenPort for FixtureAdapter {}

    impl LinterPorts for FixtureAdapter {
        type Dialogue = Self;
        type ExpressionCompiler = Self;
        type FindingCache = Self;
        type LanguageServer = Self;
        type SourceTree = Self;

        fn dialogue(&self) -> &Self::Dialogue {
            self
        }

        fn expression_compiler(&self) -> &Self::ExpressionCompiler {
            self
        }

        fn finding_cache(&self) -> &Self::FindingCache {
            self
        }

        fn language_server(&self) -> &Self::LanguageServer {
            self
        }

        fn source_tree(&self) -> &Self::SourceTree {
            self
        }
    }

    impl ExpressionCompiler for FixtureAdapter {
        type Expression = FixtureExpression;
        type ExpressionError = PortError;

        fn try_compile_expression(
            &self,
            expression_text: &str,
        ) -> Result<Self::Expression, Self::ExpressionError> {
            self.try_count_port()
                .map(|()| FixtureExpression::from(expression_text))
        }
    }

    impl FindingCache for FixtureAdapter {
        type FindingCacheError = PortError;
        type Revision = ();

        fn try_compute_revision(&self) -> Result<Self::Revision, Self::FindingCacheError> {
            self.try_count_finding()
        }

        fn try_read_findings(
            &self,
            _revision: &Self::Revision,
        ) -> Result<FindingIndex, Self::FindingCacheError> {
            self.try_count_finding()?;
            Ok(self.findings.borrow().clone())
        }

        fn try_write_findings(
            &self,
            _revision: &Self::Revision,
            findings: &FindingIndex,
        ) -> Result<(), Self::FindingCacheError> {
            self.try_count_finding()?;
            *self.findings.borrow_mut() = findings.clone();
            Ok(())
        }
    }

    impl SourceTree for FixtureAdapter {
        type SourceTreeError = PortError;

        fn try_list_paths(&self) -> Result<Vec<SourcePath>, Self::SourceTreeError> {
            self.try_count_port()?;
            let documents = self.documents.borrow();
            let source_paths = documents
                .values()
                .map(|source_document| source_document.source_path().clone())
                .collect();
            Ok(source_paths)
        }

        fn try_read_document(
            &self,
            source_path: &SourcePath,
        ) -> Result<SourceDocument, Self::SourceTreeError> {
            self.try_count_port()?;
            Ok(self.documents.borrow()[source_path.absolute_path()].clone())
        }

        fn try_write_document(
            &self,
            source_document: &SourceDocument,
        ) -> Result<(), Self::SourceTreeError> {
            self.try_count_port()?;
            let path = source_document.source_path().absolute_path().to_path_buf();
            self.documents
                .borrow_mut()
                .insert(path, source_document.clone());
            Ok(())
        }
    }

    impl Dialogue for FixtureAdapter {
        type DialogueError = PortError;

        fn try_record_entry(&self, entry: &Entry) -> Result<(), Self::DialogueError> {
            self.try_count_port()?;
            self.entries.borrow_mut().push(entry.clone());
            Ok(())
        }

        fn try_record_error(&self, error: &dyn Error) -> Result<(), Self::DialogueError> {
            self.try_count_port()?;
            self.errors.borrow_mut().push(error.to_string());
            Ok(())
        }

        fn try_choose_class(&self, question: &Question) -> Result<Choice, Self::DialogueError> {
            self.try_count_port()?;
            self.questions.borrow_mut().push(question.clone());
            let choice = self.choices.borrow_mut().pop();
            Ok(choice.unwrap_or(Choice::DialogueEnd))
        }
    }

    impl LanguageServer for FixtureAdapter {
        type LanguageServerError = PortError;
        type Session = Self;

        fn try_open_session(&self) -> Result<Self::Session, Self::LanguageServerError> {
            self.try_count_port()?;
            Ok(self.clone())
        }
    }

    impl Session for FixtureAdapter {
        type SessionError = PortError;

        fn try_inspect_class_lists(
            &mut self,
            class_lists: &[ClassListRecord],
        ) -> Result<Vec<ClassFinding>, Self::SessionError> {
            self.try_count_port()?;
            self.list_counts.borrow_mut().push(class_lists.len());
            let mut class_findings = Vec::new();
            for (list_index, class_list) in class_lists.iter().enumerate() {
                let text = class_list.to_string();
                let class_texts: Vec<&str> = text.split(' ').collect();
                let mut distinct_classes = BTreeSet::new();
                if let Some(class_text) = class_texts
                    .iter()
                    .find(|class_text| !distinct_classes.insert(**class_text))
                {
                    let finding = helper::conflict_record_factory(class_text, class_text);
                    class_findings.push(ClassFinding::from((list_index, finding)));
                    continue;
                }
                if let Some(start_character) = text.find(SURPLUS_CLASS) {
                    let end_character = start_character + SURPLUS_CLASS.len();
                    let finding = FindingRecord::Suggestion {
                        statement: String::from("a statement"),
                        start_character,
                        end_character,
                        text: String::from("w-full"),
                    };
                    class_findings.push(ClassFinding::from((list_index, finding)));
                }
                if text.contains("block flex") {
                    for (left_class, right_class) in [("flex", "block"), ("block", "flex")] {
                        let finding = helper::conflict_record_factory(left_class, right_class);
                        class_findings.push(ClassFinding::from((list_index, finding)));
                    }
                }
                if text.contains("block flex grid") {
                    for (left_class, right_class) in [("block", "grid"), ("flex", "grid")] {
                        let finding = helper::conflict_record_factory(left_class, right_class);
                        class_findings.push(ClassFinding::from((list_index, finding)));
                    }
                }
            }
            let finding = helper::conflict_record_factory("a", "b");
            class_findings.push(ClassFinding::from((class_lists.len(), finding)));
            Ok(class_findings)
        }

        fn try_inspect_document(
            &mut self,
            source_document: &SourceDocument,
        ) -> Result<Vec<DocumentFinding>, Self::SessionError> {
            self.try_count_port()?;
            let severity = match source_document.text().contains(SURPLUS_CLASS) {
                true => Severity::Violation,
                false => Severity::Remark,
            };
            let statement = String::from("a statement");
            let position = Position::from((1, 1));
            Ok(vec![DocumentFinding::from((position, severity, statement))])
        }

        fn try_fix_document(
            &mut self,
            source_document: &SourceDocument,
        ) -> Result<SourceDocument, Self::SessionError> {
            self.try_count_port()?;
            let text = source_document.text().replace(SURPLUS_CLASS, "w-full");
            let source_path = source_document.source_path().clone();
            Ok(SourceDocument::from((source_path, text)))
        }

        fn try_close_session(self) -> Result<(), Self::SessionError> {
            self.try_count_port()
        }
    }

    impl FixtureAdapter {
        fn try_count_finding(&self) -> Result<(), PortError> {
            let mut finding_index = self.finding_index.borrow_mut();
            *finding_index += 1;
            match *finding_index > self.finding_size {
                true => Err(PortError),
                false => Ok(()),
            }
        }

        fn try_count_port(&self) -> Result<(), PortError> {
            let mut port_index = self.port_index.borrow_mut();
            *port_index += 1;
            match *port_index > self.port_size {
                true => Err(PortError),
                false => Ok(()),
            }
        }
    }

    mod helper {
        use super::*;

        pub(super) fn adapter_factory(texts: &[&str], choices: &[Choice]) -> FixtureAdapter {
            let mut documents = BTreeMap::new();
            for (index, text) in texts.iter().enumerate() {
                let source_path = source_path_factory(&format!("{index}.rs"));
                let path = source_path.absolute_path().to_path_buf();
                let text = String::from(*text);
                documents.insert(path, SourceDocument::from((source_path, text)));
            }
            let mut choices = choices.to_vec();
            choices.reverse();
            FixtureAdapter {
                port_size: usize::MAX,
                port_index: Rc::default(),
                documents: Rc::new(RefCell::new(documents)),
                entries: Rc::default(),
                questions: Rc::default(),
                choices: Rc::new(RefCell::new(choices)),
                list_counts: Rc::default(),
                errors: Rc::default(),
                finding_size: usize::MAX,
                finding_index: Rc::default(),
                findings: Rc::default(),
            }
        }

        pub(super) fn block_lint_factory(mode: LintMode) -> Lint {
            let block_pattern = BlockPattern::from((String::from("tw!["), String::from("\"")));
            Lint::from((mode, LintScope::Blocks { block_pattern }))
        }

        pub(super) fn conflict_record_factory(
            left_class: &str,
            right_class: &str,
        ) -> FindingRecord {
            FindingRecord::Conflict {
                left_class: String::from(left_class),
                right_class: String::from(right_class),
            }
        }

        pub(super) fn read_texts(fixture_adapter: &FixtureAdapter) -> Vec<String> {
            let documents = fixture_adapter.documents.borrow();
            documents
                .values()
                .map(|source_document| String::from(source_document.text()))
                .collect()
        }

        pub(super) fn count_failures(lint: &Lint, texts: &[&str], choices: &[Choice]) -> usize {
            (0..)
                .take_while(|port_size| {
                    let fixture_adapter = FixtureAdapter {
                        port_size: *port_size,
                        ..adapter_factory(texts, choices)
                    };
                    let outcome = Linter::from(fixture_adapter).dispatch_command(lint.clone());
                    outcome.is_err()
                })
                .count()
        }
    }

    #[test]
    fn a_check_reports_every_suggestion_and_every_conflict_once() {
        let texts = [r#"tw!["w-[100%]"]; tw!["block", "flex"]"#, r#"tw!["flex"]"#];
        let fixture_adapter = helper::adapter_factory(&texts, &[]);
        let linter = Linter::from(fixture_adapter.clone());

        let verdict = linter
            .dispatch_command(helper::block_lint_factory(LintMode::Check))
            .unwrap();

        let expectation = [
            Entry::SourceHeading {
                source_path: source_path_factory("0.rs"),
            },
            Entry::Suggestion {
                line: 1,
                statement: String::from("a statement"),
            },
            Entry::Conflict {
                line: 1,
                left_class: String::from("flex"),
                right_class: String::from("block"),
            },
            Entry::CheckSummary {
                suggestion_count: 1,
                conflict_count: 1,
            },
        ];
        assert_eq!(verdict, Verdict::Violation);
        assert_eq!(*fixture_adapter.entries.borrow(), expectation);
        assert_eq!(helper::read_texts(&fixture_adapter), texts);
    }

    #[test]
    fn a_check_of_clean_blocks_is_an_acceptance() {
        let fixture_adapter = helper::adapter_factory(&[r#"tw!["flex"]"#], &[]);
        let linter = Linter::from(fixture_adapter.clone());

        let verdict = linter
            .dispatch_command(helper::block_lint_factory(LintMode::Check))
            .unwrap();

        let entry = Entry::CheckSummary {
            suggestion_count: 0,
            conflict_count: 0,
        };
        assert_eq!(verdict, Verdict::Acceptance);
        assert_eq!(*fixture_adapter.entries.borrow(), [entry]);
    }

    #[test]
    fn a_tree_without_a_block_is_an_error() {
        let linter = Linter::from(helper::adapter_factory(&["fn main() {}"], &[]));

        let outcome = linter.dispatch_command(helper::block_lint_factory(LintMode::Check));

        assert_eq!(outcome, Err(LinterError::BlockAbsence));
    }

    #[test]
    fn a_batch_joins_the_blocks_of_files_up_to_its_size() {
        let batch_size = BlockLinter::<FixtureAdapter>::BATCH_SIZE;
        let texts = ["gap", "p"].map(|class_text| {
            (1..batch_size)
                .map(|index| format!(r#"tw!["{class_text}-{index}"];"#))
                .collect::<String>()
        });
        let fixture_adapter = helper::adapter_factory(&[&texts[0], &texts[1]], &[]);
        let linter = Linter::from(fixture_adapter.clone());

        let verdict = linter
            .dispatch_command(helper::block_lint_factory(LintMode::Check))
            .unwrap();

        let expectation = [batch_size, batch_size - 2];
        assert_eq!(verdict, Verdict::Acceptance);
        assert_eq!(*fixture_adapter.list_counts.borrow(), expectation);
    }

    #[test]
    fn a_second_check_inspects_new_lists_alone() {
        let texts = [
            r#"tw!["block", "flex"]; tw!["block", "flex"]"#,
            r#"tw!["gap-2"]"#,
        ];
        let fixture_adapter = helper::adapter_factory(&texts, &[]);
        let linter = Linter::from(fixture_adapter.clone());
        let lint = helper::block_lint_factory(LintMode::Check);
        let first_verdict = linter.dispatch_command(lint.clone()).unwrap();
        let entries = fixture_adapter.entries.take();

        let next_verdict = linter.dispatch_command(lint.clone()).unwrap();

        assert_eq!(next_verdict, first_verdict);
        assert_eq!(*fixture_adapter.entries.borrow(), entries);
        assert_eq!(*fixture_adapter.list_counts.borrow(), [2]);
        let next_adapter = FixtureAdapter {
            findings: fixture_adapter.findings.clone(),
            ..helper::adapter_factory(&[r#"tw!["gap-2"]; tw!["p-2"]"#], &[])
        };
        let next_linter = Linter::from(next_adapter.clone());
        assert_eq!(next_linter.dispatch_command(lint), Ok(Verdict::Acceptance));
        assert_eq!(*next_adapter.list_counts.borrow(), [1]);
        assert_eq!(next_adapter.findings.borrow().list_findings().len(), 2);
    }

    #[test]
    fn an_error_of_the_cache_reaches_the_report_and_changes_no_verdict() {
        let adapters = [0, 1, 2].map(|finding_size| FixtureAdapter {
            finding_size,
            ..helper::adapter_factory(&[r#"tw!["block", "flex"]"#], &[])
        });

        let verdicts = adapters.clone().map(|fixture_adapter| {
            let lint = helper::block_lint_factory(LintMode::Check);
            Linter::from(fixture_adapter).dispatch_command(lint)
        });

        let error_counts = adapters.map(|fixture_adapter| fixture_adapter.errors.take().len());
        assert_eq!(verdicts, [const { Ok(Verdict::Violation) }; 3]);
        assert_eq!(error_counts, [1, 2, 1]);
    }

    #[test]
    fn a_warning_nobody_receives_ends_the_lint() {
        let adapters = [0, 1].map(|finding_size| FixtureAdapter {
            finding_size,
            port_size: 2,
            ..helper::adapter_factory(&[r#"tw!["flex"]"#], &[])
        });

        let outcomes = adapters.map(|fixture_adapter| {
            let lint = helper::block_lint_factory(LintMode::Check);
            Linter::from(fixture_adapter).dispatch_command(lint)
        });

        let error = LinterError::Dialogue { error: PortError };
        assert_eq!(outcomes, [Err(error.clone()), Err(error)]);
    }

    #[test]
    fn a_fix_rewrites_every_block_and_counts_what_it_did() {
        let texts = [
            r#"tw!["w-[100%]", "flex", "flex"]"#,
            r#"tw!["block", "flex"]"#,
            "tw![\n    \"flex\",\n]",
        ];
        let fixture_adapter = helper::adapter_factory(&texts, &[]);
        let linter = Linter::from(fixture_adapter.clone());

        let verdict = linter
            .dispatch_command(helper::block_lint_factory(LintMode::Fix))
            .unwrap();

        let entry = Entry::FixSummary {
            fix_count: 1,
            layout_count: 1,
            conflict_count: 1,
        };
        let expectation = [
            "tw![\n    \"w-full\",\n    \"flex\",\n]",
            "tw![\n    \"block\",\n    \"flex\",\n]",
            "tw![\n    \"flex\",\n]",
        ];
        assert_eq!(verdict, Verdict::Acceptance);
        assert_eq!(fixture_adapter.entries.borrow().last(), Some(&entry));
        assert_eq!(helper::read_texts(&fixture_adapter), expectation);
    }

    #[test]
    fn a_fix_counts_the_conflicts_a_check_after_it_reports() {
        let texts = [
            r#"tw!["flex", "flex"]"#,
            r#"tw!["block", "flex", "block"]; tw!["block", "flex"]"#,
        ];
        let fixture_adapter = helper::adapter_factory(&texts, &[]);
        let linter = Linter::from(fixture_adapter.clone());

        let verdict = linter
            .dispatch_command(helper::block_lint_factory(LintMode::Fix))
            .unwrap();

        let entry = Entry::FixSummary {
            fix_count: 0,
            layout_count: 3,
            conflict_count: 2,
        };
        assert_eq!(verdict, Verdict::Acceptance);
        assert_eq!(fixture_adapter.entries.borrow().last(), Some(&entry));
        let check = helper::block_lint_factory(LintMode::Check);
        assert_eq!(linter.dispatch_command(check), Ok(Verdict::Violation));
        let entry = Entry::CheckSummary {
            suggestion_count: 0,
            conflict_count: 2,
        };
        assert_eq!(fixture_adapter.entries.borrow().last(), Some(&entry));
    }

    #[test]
    fn a_resolution_removes_duplicates_without_a_question() {
        let texts = [r#"tw!["flex", "flex"]"#, r#"tw!["block", "flex", "block"]"#];
        let fixture_adapter = helper::adapter_factory(&texts, &[Choice::RightClass]);
        let linter = Linter::from(fixture_adapter.clone());

        let outcome = linter.dispatch_command(helper::block_lint_factory(LintMode::Resolution));

        let entry = Entry::ResolutionSummary { class_count: 3 };
        let expectation = ["tw![\n    \"flex\",\n]"; 2];
        assert_eq!(outcome, Ok(Verdict::Acceptance));
        assert_eq!(fixture_adapter.questions.borrow().len(), 1);
        assert_eq!(fixture_adapter.entries.borrow().last(), Some(&entry));
        assert_eq!(helper::read_texts(&fixture_adapter), expectation);
    }

    #[test]
    fn a_resolution_never_writes_a_block_without_a_conflict() {
        let texts = [r#"tw!["flex", "gap-2"]"#];
        let fixture_adapter = helper::adapter_factory(&texts, &[]);
        let linter = Linter::from(fixture_adapter.clone());

        let outcome = linter.dispatch_command(helper::block_lint_factory(LintMode::Resolution));

        let entry = Entry::ResolutionSummary { class_count: 0 };
        assert_eq!(outcome, Ok(Verdict::Acceptance));
        assert_eq!(*fixture_adapter.entries.borrow(), [entry]);
        assert_eq!(helper::read_texts(&fixture_adapter), texts);
    }

    #[test]
    fn the_end_of_the_dialogue_leaves_later_duplicates() {
        let texts = [r#"tw!["block", "flex", "block"]"#, r#"tw!["flex", "flex"]"#];
        let fixture_adapter = helper::adapter_factory(&texts, &[Choice::DialogueEnd]);
        let linter = Linter::from(fixture_adapter.clone());

        let outcome = linter.dispatch_command(helper::block_lint_factory(LintMode::Resolution));

        assert_eq!(outcome, Ok(Verdict::Acceptance));
        assert_eq!(helper::read_texts(&fixture_adapter), texts);
    }

    #[test]
    fn a_resolution_removes_the_class_that_loses() {
        let texts = [
            r#"tw!["block", "flex", "w-[100%]"]"#,
            r#"tw!["block", "flex"]"#,
        ];
        let choices = [Choice::LeftClass, Choice::RightClass];
        let fixture_adapter = helper::adapter_factory(&texts, &choices);
        let linter = Linter::from(fixture_adapter.clone());

        let verdict = linter
            .dispatch_command(helper::block_lint_factory(LintMode::Resolution))
            .unwrap();

        let entry = Entry::ResolutionSummary { class_count: 2 };
        let expectation = [
            "tw![\n    \"block\",\n    \"w-[100%]\",\n]",
            "tw![\n    \"flex\",\n]",
        ];
        assert_eq!(verdict, Verdict::Acceptance);
        assert_eq!(fixture_adapter.entries.borrow().last(), Some(&entry));
        assert_eq!(helper::read_texts(&fixture_adapter), expectation);
        let questions = fixture_adapter.questions.borrow();
        assert_eq!(questions[0].source_path(), &source_path_factory("0.rs"));
        assert_eq!(questions[0].line(), 1);
        assert_eq!(questions[0].left_class(), "block");
        assert_eq!(questions[0].right_class(), "flex");
    }

    #[test]
    fn a_resolution_skips_a_conflict_without_both_classes() {
        let texts = [r#"tw!["block", "flex", "grid"]"#];
        let choices = [Choice::LeftClass, Choice::Omission];
        let fixture_adapter = helper::adapter_factory(&texts, &choices);
        let linter = Linter::from(fixture_adapter.clone());

        let outcome = linter.dispatch_command(helper::block_lint_factory(LintMode::Resolution));

        assert_eq!(outcome, Ok(Verdict::Acceptance));
        assert_eq!(fixture_adapter.questions.borrow().len(), 2);
    }

    #[test]
    fn the_end_of_the_dialogue_ends_the_questions_and_preserves_the_choices() {
        let texts = [
            r#"tw!["block", "flex"]"#,
            r#"tw!["block", "flex", "grid"]"#,
            r#"tw!["block", "flex"]"#,
        ];
        let choices = [Choice::RightClass, Choice::DialogueEnd];
        let fixture_adapter = helper::adapter_factory(&texts, &choices);
        let linter = Linter::from(fixture_adapter.clone());

        let outcome = linter.dispatch_command(helper::block_lint_factory(LintMode::Resolution));

        let expectation = ["tw![\n    \"flex\",\n]", texts[1], texts[2]];
        assert_eq!(outcome, Ok(Verdict::Acceptance));
        assert_eq!(fixture_adapter.questions.borrow().len(), 2);
        assert_eq!(helper::read_texts(&fixture_adapter), expectation);
    }

    #[test]
    fn a_check_of_documents_counts_violations_alone() {
        let texts = ["w-[100%]", "flex"];
        let fixture_adapter = helper::adapter_factory(&texts, &[]);
        let linter = Linter::from(fixture_adapter.clone());
        let empty_linter = Linter::from(helper::adapter_factory(&["flex"], &[]));
        let lint = Lint::from((LintMode::Check, LintScope::Documents));

        let verdict = linter.dispatch_command(lint.clone()).unwrap();

        assert_eq!(verdict, Verdict::Violation);
        assert_eq!(fixture_adapter.entries.borrow().len(), 2);
        let empty_outcome = empty_linter.dispatch_command(lint);
        assert_eq!(empty_outcome, Ok(Verdict::Acceptance));
    }

    #[test]
    fn a_fix_of_documents_writes_what_changed() {
        let fixture_adapter = helper::adapter_factory(&["w-[100%]", "flex"], &[]);
        let linter = Linter::from(fixture_adapter.clone());
        let lint = Lint::from((LintMode::Fix, LintScope::Documents));

        let verdict = linter.dispatch_command(lint).unwrap();

        assert_eq!(verdict, Verdict::Acceptance);
        assert_eq!(helper::read_texts(&fixture_adapter), ["w-full", "flex"]);
    }

    #[test]
    fn every_error_of_a_port_ends_the_lint() {
        let texts = [r#"tw!["w-[100%]", "block", "flex"]"#];
        let lints = [
            helper::block_lint_factory(LintMode::Check),
            helper::block_lint_factory(LintMode::Fix),
            helper::block_lint_factory(LintMode::Resolution),
            Lint::from((LintMode::Check, LintScope::Documents)),
            Lint::from((LintMode::Fix, LintScope::Documents)),
        ];

        let failure_counts = lints
            .map(|lint| helper::count_failures(&lint, &texts, &[Choice::LeftClass]));

        assert_eq!(failure_counts, [11, 13, 12, 6, 6]);
        assert_eq!(PortError.to_string(), "the port has an error");
    }
}
