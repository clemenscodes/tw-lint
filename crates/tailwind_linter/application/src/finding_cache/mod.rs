pub mod index;

use crate::finding_cache::index::FindingIndex;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait FindingCache: DrivenPort {
    type FindingCacheError: Error;
    type Revision;

    fn try_compute_revision(&self) -> Result<Self::Revision, Self::FindingCacheError>;

    fn try_read_findings(
        &self,
        revision: &Self::Revision,
    ) -> Result<FindingIndex, Self::FindingCacheError>;

    fn try_write_findings(
        &self,
        revision: &Self::Revision,
        findings: &FindingIndex,
    ) -> Result<(), Self::FindingCacheError>;
}
