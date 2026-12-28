pub mod configuration;

mod connection;
mod error;
mod server_process;
mod session;

pub use error::LanguageServerError;
pub use session::Session;

use crate::configuration::ServerConfiguration;
use crate::connection::Connection;
use crate::server_process::ServerProcess;
use crate::session::server_session::ServerSession;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use std::fs;
use std::io::{BufReader, BufWriter};
use std::process::Stdio;
use std::time::Duration;
use tailwind_linter_application::language_server::LanguageServer as LanguageServerPort;
use url::Url;

#[derive(Clone, Debug)]
pub struct LanguageServer {
    configuration: ServerConfiguration,
}

impl Layer for LanguageServer {
    type Layer = InfrastructureLayer;
}

impl Adapter for LanguageServer {}

impl Port for LanguageServer {}

impl DrivenPort for LanguageServer {}

impl From<ServerConfiguration> for LanguageServer {
    fn from(configuration: ServerConfiguration) -> Self {
        Self { configuration }
    }
}

impl LanguageServer {
    const SILENCE_LIMIT: Duration = Duration::from_secs(120);

    fn try_resolve_root_url(&self) -> Result<Url, LanguageServerError> {
        let root = self.configuration.root();
        fs::canonicalize(root)
            .map_err(|error| {
                let path = root.to_path_buf();
                LanguageServerError::Root { path, error }
            })
            .and_then(|path| {
                Url::from_directory_path(&path).or(Err(LanguageServerError::Path { path }))
            })
    }

    fn try_start_session(&self) -> Result<ServerSession, LanguageServerError> {
        let root_url = self.try_resolve_root_url()?;
        let mut command = self.configuration.compose_command();
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| {
                let path = self.configuration.server_program().to_path_buf();
                LanguageServerError::Program { path, error }
            })?;
        let server_setting = self.configuration.compose_server_setting();
        child
            .stdout
            .take()
            .zip(child.stdin.take())
            .ok_or(LanguageServerError::ConnectionEnd)
            .map(|(output, input)| (BufReader::new(output), BufWriter::new(input)))
            .map(|(output, input)| {
                Connection::from((output, input, server_setting, Self::SILENCE_LIMIT))
            })
            .map(|connection| {
                let languages = self.configuration.languages().clone();
                ServerSession::from((
                    connection,
                    root_url,
                    languages,
                    Some(ServerProcess::from(child)),
                ))
            })
            .and_then(ServerSession::try_exchange_capabilities)
    }

    pub(crate) fn try_reuse_session<'session>(
        &self,
        maybe_session: &'session mut Option<ServerSession>,
    ) -> Result<&'session mut ServerSession, LanguageServerError> {
        match maybe_session {
            Some(session) => Ok(session),
            None => self
                .try_start_session()
                .map(|session| maybe_session.insert(session)),
        }
    }
}

impl LanguageServerPort for LanguageServer {
    type LanguageServerError = LanguageServerError;
    type Session = Session;

    fn try_open_session(&self) -> Result<Self::Session, Self::LanguageServerError> {
        self.try_start_session()
            .map(|first_session| Session::from((self.clone(), first_session)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::path::{Path, PathBuf};
    use tailwind_linter_application::language_server::session::Session as SessionPort;
    use tailwind_linter_application::language_server::session::class_finding::ClassFinding;
    use tailwind_linter_application::record::class_list::ClassListRecord;
    use tailwind_linter_application::record::class_list::tests::fixture::class_list_record_factory;
    use tailwind_linter_application::record::finding::FindingRecord;
    use tailwind_linter_application::setting::Setting;
    use tailwind_linter_application::setting::layer::SettingLayer;
    use tailwind_linter_application::source_tree::document::SourceDocument;
    use tailwind_linter_application::source_tree::path::SourcePath;

    mod helper {
        use super::*;

        pub(super) fn language_server_factory(
            root: &Path,
            server_program: &Path,
        ) -> LanguageServer {
            let setting_layer = SettingLayer {
                root: Some(root.to_path_buf()),
                style_sheet: Some(PathBuf::from("tailwind.css")),
                source_patterns: vec![String::from("*.rs")],
                class_expressions: vec![String::from("x")],
                container_expression: Some(String::from("y")),
                server_program: Some(server_program.to_path_buf()),
                ..SettingLayer::default()
            };
            let setting = Setting::try_from(setting_layer).unwrap();
            LanguageServer::from(ServerConfiguration::from(&setting))
        }
    }

    #[test]
    fn the_real_server_finds_a_suggestion_and_a_conflict() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
        let server_program = PathBuf::from(env::var_os("TW_LINT_SERVER").unwrap());
        let language_server = helper::language_server_factory(&root, &server_program);
        let mut session = language_server.try_open_session().unwrap();
        let class_lists = [class_list_record_factory("w-[100%] block flex")];

        let class_findings = session.try_inspect_class_lists(&class_lists).unwrap();

        let suggestion_count = class_findings
            .iter()
            .filter(|class_finding| {
                matches!(class_finding.finding(), FindingRecord::Suggestion { .. })
            })
            .count();
        assert_eq!(suggestion_count, 1);
        assert_eq!(class_findings.len(), 3);
        session.try_close_session().unwrap();
    }

    #[test]
    fn several_servers_share_a_batch_and_report_in_its_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
        let server_program = PathBuf::from(env::var_os("TW_LINT_SERVER").unwrap());
        let language_server = helper::language_server_factory(&root, &server_program);
        let mut session = language_server.try_open_session().unwrap();
        let mut class_lists: Vec<ClassListRecord> = (0..500)
            .map(|list_index| class_list_record_factory(format!("order-{list_index}").as_str()))
            .collect();
        for list_index in [0, 499, 250, 499] {
            class_lists.insert(list_index, class_list_record_factory("w-[100%] flex"));
        }
        class_lists.push(class_list_record_factory("h-[100%] flex"));

        let class_findings = session.try_inspect_class_lists(&class_lists).unwrap();

        let list_indices: Vec<usize> = class_findings
            .iter()
            .map(ClassFinding::list_index)
            .collect();
        let expectation: Vec<usize> = class_lists
            .iter()
            .enumerate()
            .filter(|(_, class_list)| class_list.to_string().contains("100%"))
            .map(|(list_index, _)| list_index)
            .collect();
        assert_eq!(expectation.len(), 5);
        assert_eq!(list_indices, expectation);
        let next_class_findings = session.try_inspect_class_lists(&class_lists).unwrap();
        assert_eq!(next_class_findings, class_findings);
        assert_eq!(session.try_inspect_class_lists(&[]).unwrap(), []);
        session.try_close_session().unwrap();
    }

    #[test]
    fn a_further_server_that_never_starts_is_an_error() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
        let server_program = PathBuf::from(env::var_os("TW_LINT_SERVER").unwrap());
        let language_server = helper::language_server_factory(&root, &server_program);
        let first_session = language_server.try_start_session().unwrap();
        let language_server = helper::language_server_factory(&root, Path::new("/absent/server"));
        let mut session = Session::from((language_server, first_session));
        let class_lists: Vec<ClassListRecord> = (0..500)
            .map(|list_index| class_list_record_factory(format!("order-{list_index}").as_str()))
            .collect();

        let outcome = session.try_inspect_class_lists(&class_lists);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("spawning language server `/absent/server`: "));
    }

    #[test]
    fn an_absent_style_sheet_is_an_error() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let server_program = PathBuf::from(env::var_os("TW_LINT_SERVER").unwrap());
        let language_server = helper::language_server_factory(&root, &server_program);
        let mut session = language_server.try_open_session().unwrap();

        let outcome = session.try_inspect_class_lists(&[class_list_record_factory("flex")]);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("loading the Tailwind project: "));
    }

    #[test]
    fn the_first_server_inspects_and_fixes_a_document() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
        let server_program = PathBuf::from(env::var_os("TW_LINT_SERVER").unwrap());
        let language_server = helper::language_server_factory(&root, &server_program);
        let mut session = language_server.try_open_session().unwrap();
        let source_path = SourcePath::from((root.as_path(), root.join("a.html")));
        let text = String::from("<p>a text without a class</p>");
        let source_document = SourceDocument::from((source_path, text));

        let document_findings = session.try_inspect_document(&source_document).unwrap();
        let fixed_document = session.try_fix_document(&source_document).unwrap();

        assert_eq!(document_findings, []);
        assert_eq!(fixed_document, source_document);
        session.try_close_session().unwrap();
    }

    #[test]
    fn an_absent_root_is_an_error() {
        let root = Path::new("/absent");
        let language_server = helper::language_server_factory(root, Path::new("cat"));

        let outcome = language_server.try_open_session();

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("canonicalizing root /absent: "));
    }

    #[test]
    fn an_absent_server_is_an_error() {
        let server_program = Path::new("/absent/server");
        let language_server = helper::language_server_factory(Path::new("/"), server_program);

        let outcome = language_server.try_open_session();

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("spawning language server `/absent/server`: "));
    }
}
