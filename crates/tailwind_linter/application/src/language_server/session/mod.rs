pub mod class_finding;

use crate::language_server::document_finding::DocumentFinding;
use crate::language_server::session::class_finding::ClassFinding;
use crate::source_tree::document::SourceDocument;
use domain_driven_design_core::port::DrivenPort;
use std::error::Error;
use tailwind_linter_core_class::list::ClassList;

pub trait Session: DrivenPort {
    type SessionError: Error;

    fn try_inspect_class_lists(
        &mut self,
        class_lists: &[ClassList],
    ) -> Result<Vec<ClassFinding>, Self::SessionError>;

    fn try_inspect_document(
        &mut self,
        source_document: &SourceDocument,
    ) -> Result<Vec<DocumentFinding>, Self::SessionError>;

    fn try_fix_document(
        &mut self,
        source_document: &SourceDocument,
    ) -> Result<SourceDocument, Self::SessionError>;

    fn try_close_session(self) -> Result<(), Self::SessionError>;
}
