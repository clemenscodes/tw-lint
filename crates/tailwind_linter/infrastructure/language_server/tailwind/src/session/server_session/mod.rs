mod class_document;
mod document_text;

use crate::connection::Connection;
use crate::error::LanguageServerError;
use crate::server_process::ServerProcess;
use crate::session::server_session::class_document::ClassDocument;
use crate::session::server_session::document_text::DocumentText;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use lsp_types::{CodeActionOrCommand, Diagnostic, DiagnosticSeverity, TextEdit};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;
use std::process;
use tailwind_linter_application::language_server::document_finding::DocumentFinding;
use tailwind_linter_application::language_server::document_finding::position::Position;
use tailwind_linter_application::language_server::document_finding::severity::Severity;
use tailwind_linter_application::language_server::session::Session as SessionPort;
use tailwind_linter_application::language_server::session::class_finding::ClassFinding;
use tailwind_linter_application::record::class_list::ClassListRecord;
use tailwind_linter_application::source_tree::document::SourceDocument;
use url::Url;

#[derive(Debug)]
pub(crate) struct ServerSession {
    connection: Connection,
    root_url: Url,
    languages: BTreeMap<String, String>,
    maybe_server_process: Option<ServerProcess>,
    diagnostic_provider: bool,
    class_document_version: i32,
}

impl Layer for ServerSession {
    type Layer = InfrastructureLayer;
}

impl Adapter for ServerSession {}

impl Port for ServerSession {}

impl DrivenPort for ServerSession {}

impl
    From<(
        Connection,
        Url,
        BTreeMap<String, String>,
        Option<ServerProcess>,
    )> for ServerSession
{
    fn from(
        (connection, root_url, languages, maybe_server_process): (
            Connection,
            Url,
            BTreeMap<String, String>,
            Option<ServerProcess>,
        ),
    ) -> Self {
        Self {
            connection,
            root_url,
            languages,
            maybe_server_process,
            diagnostic_provider: false,
            class_document_version: 0,
        }
    }
}

impl ServerSession {
    const CLASS_DOCUMENT_NAME: &str = "__twlint_synthetic.html";

    pub(crate) fn try_exchange_capabilities(mut self) -> Result<Self, LanguageServerError> {
        let params = json!({
            "processId": process::id(),
            "rootUri": self.root_url,
            "capabilities": {
                "workspace": {
                    "configuration": true,
                    "didChangeConfiguration": {},
                    "didChangeWatchedFiles": { "dynamicRegistration": true }
                },
                "textDocument": {
                    "publishDiagnostics": {},
                    "diagnostic": { "dynamicRegistration": false },
                    "codeAction": { "codeActionLiteralSupport": {
                        "codeActionKind": { "valueSet": ["quickfix", "source"] }
                    } }
                }
            },
            "workspaceFolders": [{ "uri": self.root_url, "name": "root" }]
        });
        let initialization = self.connection.try_request("initialize", params)?;
        self.diagnostic_provider = !initialization["capabilities"]["diagnosticProvider"].is_null();
        self.connection.send_notification("initialized", json!({}));
        Ok(self)
    }

    fn open_document(&self, url: &Url, language: &str, text: &str) {
        let params = json!({ "textDocument": {
            "uri": url, "languageId": language, "version": 1, "text": text
        } });
        self.connection
            .send_notification("textDocument/didOpen", params);
    }

    fn close_document(&self, url: &Url) {
        let params = json!({ "textDocument": { "uri": url } });
        self.connection
            .send_notification("textDocument/didClose", params);
    }

    fn change_class_document(&self, url: &Url, text: &str) {
        if self.class_document_version == 1 {
            return self.open_document(url, "html", text);
        }
        let params = json!({
            "textDocument": { "uri": url, "version": self.class_document_version },
            "contentChanges": [{ "text": text }]
        });
        self.connection
            .send_notification("textDocument/didChange", params);
    }

    fn compose_class_document_url(&self) -> Url {
        let mut url = self.root_url.clone();
        let path = format!("{}{}", url.path(), Self::CLASS_DOCUMENT_NAME);
        url.set_path(&path);
        url
    }

    fn try_compose_url(path: &Path) -> Result<Url, LanguageServerError> {
        Url::from_file_path(path).map_err(|()| {
            let path = path.to_path_buf();
            LanguageServerError::Path { path }
        })
    }

    fn select_language(&self, path: &Path) -> String {
        let extension = path
            .extension()
            .map(OsStr::to_string_lossy)
            .unwrap_or_default();
        match extension.as_ref() {
            "rs" if self.languages.contains_key("rust") => String::from("rust"),
            language => String::from(language),
        }
    }

    fn try_diagnose_document(
        &mut self,
        url: &Url,
        source_document: &SourceDocument,
    ) -> Result<Vec<Diagnostic>, LanguageServerError> {
        let language = self.select_language(source_document.source_path().absolute_path());
        self.open_document(url, &language, source_document.text());
        let params = json!({ "textDocument": { "uri": url } });
        if self.diagnostic_provider {
            return self
                .connection
                .try_request("textDocument/diagnostic", params)
                .and_then(|mut answer| Self::try_parse_list(answer["items"].take()));
        }
        match self
            .connection
            .try_request("textDocument/documentColor", params)
        {
            Ok(_) | Err(LanguageServerError::Response { .. }) => {
                Ok(self.connection.drain_diagnostics(url))
            }
            Err(error) => Err(error),
        }
    }

    fn try_list_text_edits(
        &mut self,
        url: &Url,
        diagnostic: &Diagnostic,
    ) -> Result<Vec<TextEdit>, LanguageServerError> {
        let params = json!({
            "textDocument": { "uri": url },
            "range": diagnostic.range,
            "context": { "diagnostics": [diagnostic] }
        });
        self.connection
            .try_request("textDocument/codeAction", params)
            .and_then(Self::try_parse_list)
            .map(|code_actions| {
                code_actions
                    .into_iter()
                    .filter_map(|code_action| Self::maybe_text_edits(url, code_action))
                    .flatten()
                    .collect()
            })
    }

    fn maybe_text_edits(url: &Url, code_action: CodeActionOrCommand) -> Option<Vec<TextEdit>> {
        match code_action {
            CodeActionOrCommand::CodeAction(code_action) => code_action
                .edit
                .and_then(|edit| edit.changes)
                .and_then(|edit_changes| {
                    edit_changes
                        .into_iter()
                        .find(|(edit_url, _)| edit_url.as_str() == url.as_str())
                })
                .map(|(_, text_edits)| text_edits),
            CodeActionOrCommand::Command(_) => None,
        }
    }

    fn try_parse_list<Item>(answer: Value) -> Result<Vec<Item>, LanguageServerError>
    where
        Item: for<'answer> Deserialize<'answer>,
    {
        serde_json::from_value::<Option<Vec<Item>>>(answer)
            .map(Option::unwrap_or_default)
            .map_err(LanguageServerError::from)
    }

    fn translate_diagnostic(diagnostic: Diagnostic) -> DocumentFinding {
        let start_position = diagnostic.range.start;
        let line = start_position.line + 1;
        let column = start_position.character + 1;
        let position = Position::from((line, column));
        let severity = match diagnostic.severity <= Some(DiagnosticSeverity::WARNING) {
            true => Severity::Violation,
            false => Severity::Remark,
        };
        DocumentFinding::from((position, severity, diagnostic.message))
    }
}

impl SessionPort for ServerSession {
    type SessionError = LanguageServerError;

    fn try_inspect_class_lists(
        &mut self,
        class_lists: &[ClassListRecord],
    ) -> Result<Vec<ClassFinding>, Self::SessionError> {
        let url = self.compose_class_document_url();
        self.class_document_version += 1;
        let class_document = ClassDocument::from((class_lists, self.class_document_version));
        self.change_class_document(&url, &class_document.to_string());
        self.connection
            .try_await_diagnostics(&url, |diagnostic| class_document.matches_marker(diagnostic))
            .map(|diagnostics| class_document.translate_diagnostics(diagnostics))
    }

    fn try_inspect_document(
        &mut self,
        source_document: &SourceDocument,
    ) -> Result<Vec<DocumentFinding>, Self::SessionError> {
        let url = Self::try_compose_url(source_document.source_path().absolute_path())?;
        let diagnostics = self.try_diagnose_document(&url, source_document)?;
        let document_findings = diagnostics
            .into_iter()
            .map(Self::translate_diagnostic)
            .collect();
        self.close_document(&url);
        Ok(document_findings)
    }

    fn try_fix_document(
        &mut self,
        source_document: &SourceDocument,
    ) -> Result<SourceDocument, Self::SessionError> {
        let source_path = source_document.source_path();
        let url = Self::try_compose_url(source_path.absolute_path())?;
        let mut text_edits = Vec::new();
        for diagnostic in self.try_diagnose_document(&url, source_document)? {
            text_edits.extend(self.try_list_text_edits(&url, &diagnostic)?);
        }
        let text = DocumentText::from(source_document.text()).rewrite_text(text_edits);
        self.close_document(&url);
        Ok(SourceDocument::from((source_path.clone(), text)))
    }

    fn try_close_session(self) -> Result<(), Self::SessionError> {
        drop(self.maybe_server_process);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::tests::SILENCE_LIMIT;
    use crate::connection::tests::helper::{cursor_factory, read_messages};
    use std::io::{self, PipeWriter};
    use std::path::PathBuf;
    use tailwind_linter_application::record::class_list::tests::fixture::class_list_record_factory;
    use tailwind_linter_application::source_tree::path::SourcePath;

    mod fixture {
        use super::*;

        pub(super) fn diagnostic_factory(message: &str) -> Value {
            let start_position = json!({ "line": 0, "character": 4 });
            let end_position = json!({ "line": 0, "character": 12 });
            let range = json!({ "start": start_position, "end": end_position });
            json!({ "range": range, "severity": 2, "message": message })
        }

        pub(super) fn publication_factory(path: &str, version: i32) -> Value {
            let diagnostics = [
                diagnostic_factory("'block' applies the same as 'flex'"),
                diagnostic_factory(&format!("'twlint-{version}' is not a valid value.")),
            ];
            json!({
                "method": "textDocument/publishDiagnostics",
                "params": { "uri": format!("file:///root/{path}"), "diagnostics": diagnostics }
            })
        }

        pub(super) fn initialization_factory(capabilities: Value) -> Value {
            json!({ "id": 1, "result": { "capabilities": capabilities } })
        }

        pub(super) fn code_action_factory() -> Value {
            let range = diagnostic_factory("")["range"].take();
            let edits = json!([{ "range": range, "newText": "w-full" }]);
            let changes = json!({ "file:///root/a.rs": edits });
            json!({ "title": "Replace", "edit": { "changes": changes } })
        }

        pub(super) fn source_document_factory() -> SourceDocument {
            let absolute_path = PathBuf::from("/root/a.rs");
            let source_path = SourcePath::from((Path::new("/root"), absolute_path));
            SourceDocument::from((source_path, String::from("tw! w-[100%] flex")))
        }
    }

    mod helper {
        use super::*;

        pub(super) fn session_factory(
            messages: &[Value],
            output: PipeWriter,
        ) -> Result<ServerSession, LanguageServerError> {
            let input = cursor_factory(messages);
            let connection = Connection::from((input, output, Value::Null, SILENCE_LIMIT));
            let root_url = Url::parse("file:///root/").unwrap();
            let languages = BTreeMap::from([(String::from("rust"), String::from("html"))]);
            ServerSession::from((connection, root_url, languages, None)).try_exchange_capabilities()
        }

        pub(super) fn expect_requests<Outcome>(
            messages: &[Value],
            map_session: impl Fn(&mut ServerSession) -> Result<Outcome, LanguageServerError>,
        ) -> (Outcome, Vec<Value>) {
            let (output_receiver, output) = io::pipe().unwrap();
            let mut session = session_factory(messages, output).unwrap();
            let outcome = map_session(&mut session).unwrap();
            session.try_close_session().unwrap();
            (outcome, read_messages(output_receiver))
        }

        pub(super) fn assert_errors<Outcome>(
            messages: &[Value],
            map_session: impl Fn(&mut ServerSession) -> Result<Outcome, LanguageServerError>,
        ) {
            for message_count in 0..messages.len() {
                let (_output_receiver, output) = io::pipe().unwrap();
                let outcome = session_factory(&messages[..message_count], output)
                    .and_then(|mut session| map_session(&mut session).map(drop));
                assert!(outcome.is_err());
            }
        }
    }

    #[test]
    fn class_lists_share_one_document() {
        let messages = [
            fixture::initialization_factory(json!({})),
            json!({ "id": 7, "method": "client/registerCapability", "params": {} }),
            fixture::publication_factory("foreign.html", 1),
            fixture::publication_factory("__twlint_synthetic.html", 0),
            fixture::publication_factory("__twlint_synthetic.html", 1),
            fixture::publication_factory("__twlint_synthetic.html", 1),
            fixture::publication_factory("__twlint_synthetic.html", 2),
        ];
        let class_lists = [class_list_record_factory("block flex")];
        let map_session = |session: &mut ServerSession| {
            session
                .try_inspect_class_lists(&class_lists)
                .and_then(|_| session.try_inspect_class_lists(&class_lists))
        };

        let (class_findings, requests) = helper::expect_requests(&messages, map_session);

        let methods: Vec<&str> = requests
            .iter()
            .map(|request| request["method"].as_str().unwrap_or("response"))
            .collect();
        let expectation = [
            "initialize",
            "initialized",
            "textDocument/didOpen",
            "response",
            "textDocument/didChange",
        ];
        assert_eq!(class_findings.len(), 1);
        assert_eq!(methods, expectation);
        let capabilities = &requests[0]["params"]["capabilities"];
        let expectation = json!({ "dynamicRegistration": true });
        assert_eq!(
            capabilities["workspace"]["didChangeWatchedFiles"],
            expectation
        );
        let document = &requests[4]["params"]["textDocument"];
        assert_eq!(document["uri"], "file:///root/__twlint_synthetic.html");
        assert_eq!(document["version"], 2);
        helper::assert_errors(&messages, map_session);
    }

    #[test]
    fn a_server_with_a_diagnostic_provider_reports_on_request() {
        let mut remark = fixture::diagnostic_factory("a remark");
        remark["severity"] = json!(4);
        let diagnostics = [fixture::diagnostic_factory("a violation"), remark];
        let messages = [
            fixture::initialization_factory(json!({ "diagnosticProvider": {} })),
            json!({ "id": 2, "result": { "items": diagnostics } }),
        ];
        let source_document = fixture::source_document_factory();
        let map_session = |session: &mut ServerSession| {
            session.try_inspect_document(&source_document)
        };

        let (document_findings, requests) = helper::expect_requests(&messages, map_session);

        let position = Position::from((1, 5));
        let violation = String::from("a violation");
        let remark = String::from("a remark");
        let expectation = [
            DocumentFinding::from((position, Severity::Violation, violation)),
            DocumentFinding::from((position, Severity::Remark, remark)),
        ];
        assert_eq!(document_findings, expectation);
        let document = &requests[2]["params"]["textDocument"];
        assert_eq!(document["languageId"], "rust");
        assert_eq!(document["uri"], "file:///root/a.rs");
        helper::assert_errors(&messages, map_session);
    }

    #[test]
    fn a_server_without_a_diagnostic_provider_publishes_before_its_next_answer() {
        let error = json!({ "code": -32601, "message": "an unknown method" });
        let messages = [
            fixture::initialization_factory(json!({})),
            fixture::publication_factory("a.rs", 1),
            json!({ "id": 2, "error": error }),
        ];
        let source_document = fixture::source_document_factory();
        let map_session = |session: &mut ServerSession| {
            session.try_inspect_document(&source_document)
        };

        let (document_findings, requests) = helper::expect_requests(&messages, map_session);

        assert_eq!(document_findings.len(), 2);
        assert_eq!(requests[3]["method"], "textDocument/documentColor");
        helper::assert_errors(&messages, map_session);
    }

    #[test]
    fn the_edits_of_every_code_action_fix_a_document() {
        let command = json!({ "title": "Run", "command": "run" });
        let code_actions = [fixture::code_action_factory(), command];
        let diagnostics = [fixture::diagnostic_factory("a violation")];
        let messages = [
            fixture::initialization_factory(json!({ "diagnosticProvider": {} })),
            json!({ "id": 2, "result": { "items": diagnostics } }),
            json!({ "id": 3, "result": code_actions }),
        ];
        let source_document = fixture::source_document_factory();
        let map_session = |session: &mut ServerSession| session.try_fix_document(&source_document);

        let (fixed_document, _) = helper::expect_requests(&messages, map_session);

        assert_eq!(fixed_document.text(), "tw! w-full flex");
        helper::assert_errors(&messages, map_session);
    }

    #[test]
    fn a_relative_path_is_an_error() {
        let messages = [fixture::initialization_factory(json!({}))];
        let (_output_receiver, output) = io::pipe().unwrap();
        let mut session = helper::session_factory(&messages, output).unwrap();
        let source_path = SourcePath::from((Path::new("/root"), PathBuf::from("a.html")));
        let source_document = SourceDocument::from((source_path, String::new()));

        let outcome = session.try_inspect_document(&source_document);

        let text = outcome.unwrap_err().to_string();
        assert_eq!(text, "non-absolute path a.html");
        assert!(session.try_fix_document(&source_document).is_err());
        assert_eq!(session.select_language(Path::new("a.html")), "html");
    }
}
