pub mod document;
pub mod path;

use crate::source_tree::document::SourceDocument;
use crate::source_tree::path::SourcePath;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait SourceTree: DrivenPort {
    type SourceTreeError: Error;

    fn try_list_paths(&self) -> Result<Vec<SourcePath>, Self::SourceTreeError>;

    fn try_read_document(
        &self,
        source_path: &SourcePath,
    ) -> Result<SourceDocument, Self::SourceTreeError>;

    fn try_write_document(
        &self,
        source_document: &SourceDocument,
    ) -> Result<(), Self::SourceTreeError>;
}
