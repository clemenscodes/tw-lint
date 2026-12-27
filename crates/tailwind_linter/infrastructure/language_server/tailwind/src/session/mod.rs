pub(crate) mod server_session;

use crate::LanguageServer;
use crate::error::LanguageServerError;
use crate::session::server_session::ServerSession;
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use std::collections::BTreeMap;
use std::io::BufWriter;
use std::num::NonZero;
use std::process::ChildStdin;
use std::sync::mpsc;
use std::thread;
use tailwind_linter_application::language_server::document_finding::DocumentFinding;
use tailwind_linter_application::language_server::session::Session as SessionPort;
use tailwind_linter_application::language_server::session::class_finding::ClassFinding;
use tailwind_linter_application::source_tree::document::SourceDocument;
use tailwind_linter_core_class::list::ClassList;

#[derive(Debug)]
pub struct Session {
    language_server: LanguageServer,
    first_session: ServerSession<BufWriter<ChildStdin>>,
    maybe_sessions: Vec<Option<ServerSession<BufWriter<ChildStdin>>>>,
}

impl Layer for Session {
    type Layer = InfrastructureLayer;
}

impl Adapter for Session {}

impl Port for Session {}

impl DrivenPort for Session {}

impl From<(LanguageServer, ServerSession<BufWriter<ChildStdin>>)> for Session {
    fn from(
        (language_server, first_session): (LanguageServer, ServerSession<BufWriter<ChildStdin>>),
    ) -> Self {
        Self {
            language_server,
            first_session,
            maybe_sessions: Vec::new(),
        }
    }
}

impl Session {
    const SERVER_LIMIT: usize = 4;
    const SERVER_LIST_COUNT: usize = 400;

    fn count_servers(list_count: usize) -> usize {
        let processor_count = thread::available_parallelism().map_or(1, NonZero::get);
        list_count
            .div_ceil(Self::SERVER_LIST_COUNT)
            .clamp(1, Self::SERVER_LIMIT.min(processor_count))
    }

    fn group_list_indices(class_lists: &[ClassList]) -> Vec<(&ClassList, Vec<usize>)> {
        let mut index_map: BTreeMap<&ClassList, Vec<usize>> = BTreeMap::new();
        for (list_index, class_list) in class_lists.iter().enumerate() {
            index_map.entry(class_list).or_default().push(list_index);
        }
        let mut index_groups: Vec<(&ClassList, Vec<usize>)> = index_map.into_iter().collect();
        index_groups.sort_by_key(|(_, list_indices)| list_indices.first().copied());
        index_groups
    }

    fn try_inspect_distinct_lists(
        &mut self,
        class_lists: &[ClassList],
    ) -> Result<Vec<ClassFinding>, LanguageServerError> {
        let server_count = Self::count_servers(class_lists.len());
        let part_size = class_lists.len().div_ceil(server_count);
        let (first_part, further_lists) = class_lists.split_at(part_size);
        let session_count = self.maybe_sessions.len().max(server_count - 1);
        self.maybe_sessions.resize_with(session_count, || None);
        let language_server = &self.language_server;
        let (outcome_sender, outcome_receiver) = mpsc::channel();
        let first_outcome = thread::scope(|scope| {
            let parts = further_lists.chunks(part_size.max(1));
            for (part_index, (part, maybe_session)) in parts
                .zip(&mut self.maybe_sessions)
                .enumerate()
            {
                let outcome_sender = outcome_sender.clone();
                scope.spawn(move || {
                    let outcome = language_server
                        .try_reuse_session(maybe_session)
                        .and_then(|session| session.try_inspect_class_lists(part));
                    outcome_sender.send((part_index + 1, outcome))
                });
            }
            self.first_session.try_inspect_class_lists(first_part)
        });
        drop(outcome_sender);
        let mut class_findings = first_outcome?;
        for (part_index, outcome) in outcome_receiver {
            let part_start = part_index * part_size;
            class_findings.extend(outcome?.iter().map(|class_finding| {
                let list_index = part_start + class_finding.list_index();
                ClassFinding::from((list_index, class_finding.finding().clone()))
            }));
        }
        Ok(class_findings)
    }
}

impl SessionPort for Session {
    type SessionError = LanguageServerError;

    fn try_inspect_class_lists(
        &mut self,
        class_lists: &[ClassList],
    ) -> Result<Vec<ClassFinding>, Self::SessionError> {
        let index_groups = Self::group_list_indices(class_lists);
        let distinct_lists: Vec<ClassList> = index_groups
            .iter()
            .map(|(class_list, _)| (*class_list).clone())
            .collect();
        let distinct_findings = self.try_inspect_distinct_lists(&distinct_lists)?;
        let mut class_findings: Vec<ClassFinding> = distinct_findings
            .iter()
            .flat_map(|class_finding| {
                index_groups
                    .get(class_finding.list_index())
                    .into_iter()
                    .flat_map(|(_, list_indices)| list_indices)
                    .map(|list_index| {
                        ClassFinding::from((*list_index, class_finding.finding().clone()))
                    })
            })
            .collect();
        class_findings.sort_by_key(ClassFinding::list_index);
        Ok(class_findings)
    }

    fn try_inspect_document(
        &mut self,
        source_document: &SourceDocument,
    ) -> Result<Vec<DocumentFinding>, Self::SessionError> {
        self.first_session.try_inspect_document(source_document)
    }

    fn try_fix_document(
        &mut self,
        source_document: &SourceDocument,
    ) -> Result<SourceDocument, Self::SessionError> {
        self.first_session.try_fix_document(source_document)
    }

    fn try_close_session(self) -> Result<(), Self::SessionError> {
        self.maybe_sessions
            .into_iter()
            .flatten()
            .try_for_each(ServerSession::try_close_session)
            .and_then(|()| self.first_session.try_close_session())
    }
}
