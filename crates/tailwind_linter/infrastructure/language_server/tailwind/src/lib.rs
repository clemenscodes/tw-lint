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
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use lsp_types::Url;
use std::fs;
use std::io::{BufReader, BufWriter};
use std::process::{ChildStdin, Stdio};
use std::time::Duration;
use tailwind_linter_application::language_server::LanguageServer as LanguageServerPort;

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
}

impl LanguageServerPort for LanguageServer {
    type LanguageServerError = LanguageServerError;
    type Session = Session<BufWriter<ChildStdin>>;

    fn try_open_session(&self) -> Result<Self::Session, Self::LanguageServerError> {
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
                Session::from((
                    connection,
                    root_url,
                    languages,
                    Some(ServerProcess::from(child)),
                ))
            })
            .and_then(Session::try_exchange_capabilities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::path::{Path, PathBuf};
    use tailwind_linter_application::language_server::session::Session as SessionPort;
    use tailwind_linter_application::setting::Setting;
    use tailwind_linter_application::setting::layer::SettingLayer;
    use tailwind_linter_core_class::list::ClassList;
    use tailwind_linter_core_finding::Finding;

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
        let class_lists = [ClassList::from("w-[100%] block flex")];

        let class_findings = session.try_inspect_class_lists(&class_lists).unwrap();

        let suggestion_count = class_findings
            .iter()
            .filter(|class_finding| matches!(class_finding.finding(), Finding::Suggestion { .. }))
            .count();
        assert_eq!(suggestion_count, 1);
        assert_eq!(class_findings.len(), 3);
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
