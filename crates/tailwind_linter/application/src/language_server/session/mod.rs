pub mod class_finding;

use crate::language_server::document_finding::DocumentFinding;
use crate::language_server::session::class_finding::ClassFinding;
use crate::record::class_list::ClassListRecord;
use crate::source_tree::document::SourceDocument;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait Session: DrivenPort {
    type SessionError: Error;

    fn try_inspect_class_lists(
        &mut self,
        class_lists: &[ClassListRecord],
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
