use crate::dialogue::Dialogue;
use crate::dialogue::entry::Entry;
use crate::language_server::LanguageServer;
use crate::language_server::document_finding::severity::Severity;
use crate::language_server::session::Session;
use crate::lint::mode::LintMode;
use crate::linter::error::{LinterError, LinterPortsError};
use crate::linter::ports::LinterPorts;
use crate::linter::verdict::Verdict;
use crate::source_tree::SourceTree;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct DocumentLinter<'ports, LinterPortsType> {
    linter_ports: &'ports LinterPortsType,
}

impl<LinterPortsType> Layer for DocumentLinter<'_, LinterPortsType> {
    type Layer = ApplicationLayer;
}

impl<'ports, LinterPortsType> From<&'ports LinterPortsType>
    for DocumentLinter<'ports, LinterPortsType>
{
    fn from(linter_ports: &'ports LinterPortsType) -> Self {
        Self { linter_ports }
    }
}

impl<LinterPortsType: LinterPorts> DocumentLinter<'_, LinterPortsType> {
    pub(crate) fn try_lint_documents(
        &self,
        mode: LintMode,
    ) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        match mode {
            LintMode::Check | LintMode::Resolution => self.try_check_documents(),
            LintMode::Fix => self.try_fix_documents(),
        }
    }

    fn try_check_documents(&self) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        let source_tree = self.linter_ports.source_tree();
        let dialogue = self.linter_ports.dialogue();
        let mut session = self
            .linter_ports
            .language_server()
            .try_open_session()
            .map_err(LinterError::wrap_language_server_error)?;
        let source_paths = source_tree
            .try_list_paths()
            .map_err(LinterError::wrap_source_tree_error)?;
        let mut violation_count = 0;
        for source_path in source_paths {
            let source_document = source_tree
                .try_read_document(&source_path)
                .map_err(LinterError::wrap_source_tree_error)?;
            let document_findings = session
                .try_inspect_document(&source_document)
                .map_err(LinterError::wrap_language_server_error)?;
            for document_finding in document_findings {
                violation_count += match document_finding.severity() {
                    Severity::Violation => 1,
                    Severity::Remark => 0,
                };
                let entry = Entry::DocumentFinding {
                    source_path: source_path.clone(),
                    document_finding,
                };
                dialogue
                    .try_record_entry(&entry)
                    .map_err(LinterError::wrap_dialogue_error)?;
            }
        }
        session
            .try_close_session()
            .map(|()| Verdict::from(violation_count))
            .map_err(LinterError::wrap_language_server_error)
    }

    fn try_fix_documents(&self) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        let source_tree = self.linter_ports.source_tree();
        let mut session = self
            .linter_ports
            .language_server()
            .try_open_session()
            .map_err(LinterError::wrap_language_server_error)?;
        let source_paths = source_tree
            .try_list_paths()
            .map_err(LinterError::wrap_source_tree_error)?;
        for source_path in source_paths {
            let source_document = source_tree
                .try_read_document(&source_path)
                .map_err(LinterError::wrap_source_tree_error)?;
            let fixed_document = session
                .try_fix_document(&source_document)
                .map_err(LinterError::wrap_language_server_error)?;
            if fixed_document != source_document {
                source_tree
                    .try_write_document(&fixed_document)
                    .map_err(LinterError::wrap_source_tree_error)?;
            }
        }
        session
            .try_close_session()
            .map(|()| Verdict::Acceptance)
            .map_err(LinterError::wrap_language_server_error)
    }
}
