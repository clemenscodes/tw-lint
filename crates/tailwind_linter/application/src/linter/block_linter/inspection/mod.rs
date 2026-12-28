use crate::dialogue::Dialogue;
use crate::finding_cache::FindingCache;
use crate::finding_cache::index::FindingIndex;
use crate::language_server::LanguageServer;
use crate::language_server::session::Session;
use crate::language_server::session::class_finding::ClassFinding;
use crate::linter::error::{LinterError, LinterPortsError};
use crate::linter::ports::LinterPorts;
use crate::record::class_list::ClassListRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeSet;
use std::error::Error;
use std::mem;

type PortsRevision<LinterPortsType> = <<LinterPortsType as LinterPorts>::FindingCache as FindingCache>::Revision;

type PortsSession<LinterPortsType> = <<LinterPortsType as LinterPorts>::LanguageServer as LanguageServer>::Session;

pub(crate) struct Inspection<'lint, LinterPortsType: LinterPorts> {
    linter_ports: &'lint LinterPortsType,
    maybe_revision: Option<PortsRevision<LinterPortsType>>,
    maybe_session: Option<PortsSession<LinterPortsType>>,
    last_findings: FindingIndex,
    next_findings: FindingIndex,
}

impl<LinterPortsType: LinterPorts> Layer for Inspection<'_, LinterPortsType> {
    type Layer = ApplicationLayer;
}

impl<'lint, LinterPortsType: LinterPorts> From<&'lint LinterPortsType>
    for Inspection<'lint, LinterPortsType>
{
    fn from(linter_ports: &'lint LinterPortsType) -> Self {
        Self {
            linter_ports,
            maybe_revision: None,
            maybe_session: None,
            last_findings: FindingIndex::default(),
            next_findings: FindingIndex::default(),
        }
    }
}

impl<LinterPortsType: LinterPorts> Inspection<'_, LinterPortsType> {
    pub(crate) fn try_read_cache(mut self) -> Result<Self, LinterPortsError<LinterPortsType>> {
        let finding_cache = self.linter_ports.finding_cache();
        match finding_cache.try_compute_revision() {
            Ok(revision) => {
                match finding_cache.try_read_findings(&revision) {
                    Ok(findings) => self.last_findings = findings,
                    Err(error) => self.try_record_cache_error(&error)?,
                }
                self.maybe_revision = Some(revision);
            }
            Err(error) => self.try_record_cache_error(&error)?,
        }
        Ok(self)
    }

    pub(crate) fn try_inspect_class_lists(
        &mut self,
        class_lists: &[ClassListRecord],
    ) -> Result<Vec<ClassFinding>, LinterPortsError<LinterPortsType>> {
        let findings = mem::take(&mut self.next_findings)
            | self.last_findings.select_lists(class_lists);
        let mut distinct_class_lists = BTreeSet::new();
        let new_lists: Vec<ClassListRecord> = class_lists
            .iter()
            .filter(|class_list| !findings.list_findings().contains_key(class_list))
            .filter(|class_list| distinct_class_lists.insert(*class_list))
            .cloned()
            .collect();
        let new_findings = self.try_inspect_new_lists(new_lists)?;
        self.next_findings = findings | new_findings;
        Ok(self.next_findings.compose_class_findings(class_lists))
    }

    fn try_inspect_new_lists(
        &mut self,
        new_lists: Vec<ClassListRecord>,
    ) -> Result<FindingIndex, LinterPortsError<LinterPortsType>> {
        if new_lists.is_empty() {
            return Ok(FindingIndex::default());
        }
        let session = match &mut self.maybe_session {
            Some(session) => session,
            None => {
                let session = self
                    .linter_ports
                    .language_server()
                    .try_open_session()
                    .map_err(LinterError::wrap_language_server_error)?;
                self.maybe_session.insert(session)
            }
        };
        session
            .try_inspect_class_lists(&new_lists)
            .map(|class_findings| FindingIndex::from((new_lists, class_findings)))
            .map_err(LinterError::wrap_language_server_error)
    }

    pub(crate) fn try_write_cache(mut self) -> Result<(), LinterPortsError<LinterPortsType>> {
        if let Some(session) = self.maybe_session.take() {
            session
                .try_close_session()
                .map_err(LinterError::wrap_language_server_error)?;
        }
        let outcome = match &self.maybe_revision {
            Some(revision) if self.next_findings != self.last_findings => self
                .linter_ports
                .finding_cache()
                .try_write_findings(revision, &self.next_findings),
            Some(_) | None => Ok(()),
        };
        outcome.or_else(|error| self.try_record_cache_error(&error))
    }

    fn try_record_cache_error(
        &self,
        error: &dyn Error,
    ) -> Result<(), LinterPortsError<LinterPortsType>> {
        self.linter_ports
            .dialogue()
            .try_record_error(error)
            .map_err(LinterError::wrap_dialogue_error)
    }
}
