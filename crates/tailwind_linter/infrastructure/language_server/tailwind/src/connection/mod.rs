use crate::error::LanguageServerError;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use lsp_server::{Message, Notification, Request, RequestId, Response};
use lsp_types::{Diagnostic, PublishDiagnosticsParams, Url};
use serde_json::Value;
use std::io::{self, BufRead, Write};
use std::iter;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct Connection<OutputType> {
    message_receiver: Receiver<io::Result<Message>>,
    silence_limit: Duration,
    output: OutputType,
    server_setting: Value,
    request_count: i32,
    publications: Vec<PublishDiagnosticsParams>,
}

impl<OutputType> Layer for Connection<OutputType> {
    type Layer = InfrastructureLayer;
}

impl<InputType: BufRead + Send + 'static, OutputType> From<(InputType, OutputType, Value, Duration)>
    for Connection<OutputType>
{
    fn from(
        (mut input, output, server_setting, silence_limit): (
            InputType,
            OutputType,
            Value,
            Duration,
        ),
    ) -> Self {
        let (message_sender, message_receiver) = mpsc::channel();
        thread::spawn(move || {
            iter::from_fn(|| Message::read(&mut input).transpose())
                .try_for_each(|message| message_sender.send(message))
        });
        Self {
            message_receiver,
            silence_limit,
            output,
            server_setting,
            request_count: 0,
            publications: Vec::new(),
        }
    }
}

impl<OutputType: Write> Connection<OutputType> {
    const PUBLICATION_METHOD: &str = "textDocument/publishDiagnostics";
    const CONFIGURATION_METHOD: &str = "workspace/configuration";
    const SETTING_SECTION: &str = "tailwindCSS";
    const LOG_METHOD: &str = "window/logMessage";
    const PROJECT_ERROR_START: &str = "Tailwind CSS: ";

    pub(crate) fn try_send_notification(
        &mut self,
        method: &str,
        params: Value,
    ) -> Result<(), LanguageServerError> {
        let method = String::from(method);
        let notification = Notification { method, params };
        self.try_send_message(Message::Notification(notification))
    }

    pub(crate) fn try_request(
        &mut self,
        method: &str,
        params: Value,
    ) -> Result<Value, LanguageServerError> {
        self.request_count += 1;
        let request_identifier = RequestId::from(self.request_count);
        let request = Request {
            id: request_identifier.clone(),
            method: String::from(method),
            params,
        };
        self.try_send_message(Message::Request(request))?;
        loop {
            match self.try_receive_message()? {
                Message::Response(response) if response.id == request_identifier => {
                    return match response.error {
                        Some(error) => {
                            let method = String::from(method);
                            Err(LanguageServerError::Response { method, error })
                        }
                        None => Ok(response.result.unwrap_or_default()),
                    };
                }
                message => self.try_answer_message(message)?,
            }
        }
    }

    pub(crate) fn drain_diagnostics(&mut self, url: &Url) -> Vec<Diagnostic> {
        self.publications
            .extract_if(.., |publication| publication.uri == *url)
            .flat_map(|publication| publication.diagnostics)
            .collect()
    }

    pub(crate) fn try_await_diagnostics(
        &mut self,
        url: &Url,
        matches_marker: impl Fn(&Diagnostic) -> bool,
    ) -> Result<Vec<Diagnostic>, LanguageServerError> {
        loop {
            let diagnostics = self.drain_diagnostics(url);
            if diagnostics.iter().any(&matches_marker) {
                return Ok(diagnostics);
            }
            let message = self.try_receive_message()?;
            self.try_answer_message(message)?;
        }
    }

    fn try_send_message(&mut self, message: Message) -> Result<(), LanguageServerError> {
        message
            .write(&mut self.output)
            .map_err(LanguageServerError::from)
    }

    fn try_receive_message(&mut self) -> Result<Message, LanguageServerError> {
        self.message_receiver
            .recv_timeout(self.silence_limit)
            .map_err(LanguageServerError::from)
            .and_then(|outcome| outcome.map_err(LanguageServerError::from))
    }

    fn try_answer_message(&mut self, message: Message) -> Result<(), LanguageServerError> {
        match message {
            Message::Request(request) => {
                let answer = self.compose_answer(&request);
                let response = Response::new_ok(request.id, answer);
                self.try_send_message(Message::Response(response))
            }
            Message::Notification(notification)
                if notification.method == Self::PUBLICATION_METHOD => {
                serde_json::from_value(notification.params)
                    .map(|publication| self.publications.push(publication))
                    .map_err(LanguageServerError::from)
            }
            Message::Notification(notification) if notification.method == Self::LOG_METHOD => {
                let maybe_statement = notification.params["message"]
                    .as_str()
                    .and_then(|text| text.strip_prefix(Self::PROJECT_ERROR_START))
                    .and_then(|text| text.lines().next());
                maybe_statement.map_or(Ok(()), |statement| {
                    let statement = String::from(statement);
                    Err(LanguageServerError::Project { statement })
                })
            }
            Message::Notification(_) | Message::Response(_) => Ok(()),
        }
    }

    fn compose_answer(&self, request: &Request) -> Value {
        if request.method != Self::CONFIGURATION_METHOD {
            return Value::Null;
        }
        let items = request.params["items"].as_array();
        items
            .into_iter()
            .flatten()
            .map(|item| match item["section"].as_str() {
                Some(Self::SETTING_SECTION) => self.server_setting.clone(),
                Some(_) | None => Value::Null,
            })
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::connection::tests::helper::{cursor_factory, read_messages};
    use serde_json::json;
    use std::io::{BufReader, Cursor};

    pub(crate) const SILENCE_LIMIT: Duration = Duration::from_secs(5);

    pub(crate) mod helper {
        use super::*;

        pub(crate) fn cursor_factory(messages: &[Value]) -> Cursor<Vec<u8>> {
            let mut bytes = Vec::new();
            for message in messages {
                let mut message = message.clone();
                message["jsonrpc"] = Value::from("2.0");
                let text = message.to_string();
                let message_text = format!("Content-Length: {}\r\n\r\n{text}", text.len());
                bytes.extend(message_text.into_bytes());
            }
            Cursor::new(bytes)
        }

        pub(crate) fn read_messages(output: Vec<u8>) -> Vec<Value> {
            let mut input = Cursor::new(output);
            let mut messages = Vec::new();
            while let Some(message) = Message::read(&mut input).unwrap() {
                messages.push(serde_json::to_value(message).unwrap());
            }
            messages
        }
    }

    #[test]
    fn a_connection_answers_the_server_until_its_response_arrives() {
        let items = json!([{ "section": "tailwindCSS" }, { "section": "editor" }, {}]);
        let input = cursor_factory(&[
            json!({ "id": 7, "method": "workspace/configuration", "params": { "items": items } }),
            json!({ "id": 8, "method": "client/registerCapability", "params": {} }),
            json!({ "method": "window/logMessage", "params": {} }),
            json!({ "id": 9, "result": "foreign" }),
            json!({ "id": 1, "result": "own" }),
        ]);
        let mut output = Vec::new();
        let mut connection = Connection::from((
            input,
            &mut output,
            json!("setting"),
            SILENCE_LIMIT,
        ));

        let answer = connection.try_request("initialize", json!({})).unwrap();

        let messages = read_messages(output);
        assert_eq!(answer, "own");
        assert_eq!(messages[0]["method"], "initialize");
        assert_eq!(messages[1]["result"], json!(["setting", null, null]));
        assert_eq!(messages[2]["result"], Value::Null);
        assert_eq!(messages.len(), 3);
    }

    #[test]
    fn an_error_of_the_server_names_the_method() {
        let error = json!({ "code": -32603, "message": "a defect" });
        let input = cursor_factory(&[json!({ "id": 1, "error": error })]);
        let mut connection = Connection::from((input, Vec::new(), Value::Null, SILENCE_LIMIT));

        let outcome = connection.try_request("shutdown", Value::Null);

        let text = outcome.unwrap_err().to_string();
        assert_eq!(text, "server error for shutdown: a defect");
    }

    #[test]
    fn a_publication_without_a_url_is_an_error() {
        let method = "textDocument/publishDiagnostics";
        let input = cursor_factory(&[json!({ "method": method, "params": {} })]);
        let mut connection = Connection::from((input, Vec::new(), Value::Null, SILENCE_LIMIT));

        let outcome = connection.try_request("shutdown", Value::Null);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("parsing the answer of the language server: "));
    }

    #[test]
    fn the_end_of_the_input_is_an_error() {
        let mut connection = Connection::from((
            cursor_factory(&[]),
            Vec::new(),
            Value::Null,
            SILENCE_LIMIT,
        ));

        let outcome = connection.try_request("shutdown", Value::Null);

        let text = outcome.unwrap_err().to_string();
        assert_eq!(text, "the language server closed the connection");
    }

    #[test]
    fn a_silent_server_is_an_error() {
        let (input, _output) = io::pipe().unwrap();
        let silence_limit = Duration::from_millis(1);
        let input = BufReader::new(input);
        let mut connection = Connection::from((input, Vec::new(), Value::Null, silence_limit));

        let outcome = connection.try_request("shutdown", Value::Null);

        let text = outcome.unwrap_err().to_string();
        assert_eq!(text, "the language server sent no message in time");
    }

    #[test]
    fn a_log_message_about_the_project_is_an_error() {
        let method = "window/logMessage";
        let input = cursor_factory(&[
            json!({ "method": method, "params": { "message": "Building..." } }),
            json!({ "method": method, "params": { "message": "Tailwind CSS: ENOENT\n    at" } }),
        ]);
        let mut connection = Connection::from((input, Vec::new(), Value::Null, SILENCE_LIMIT));

        let outcome = connection.try_request("shutdown", Value::Null);

        let text = outcome.unwrap_err().to_string();
        assert_eq!(text, "loading the Tailwind project: ENOENT");
    }

    #[test]
    fn an_input_that_is_no_message_is_an_error() {
        let input = Cursor::new(b"no header\r\n\r\n".to_vec());
        let mut connection = Connection::from((input, Vec::new(), Value::Null, SILENCE_LIMIT));

        let outcome = connection.try_request("shutdown", Value::Null);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("speaking to the language server: "));
    }
}
