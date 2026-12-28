use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use tailwind_linter_application::lint::scope::LintScope;
use tailwind_linter_application::setting::Setting;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ServerConfiguration {
    root: PathBuf,
    languages: BTreeMap<String, String>,
    server_program: PathBuf,
    maybe_node_program: Option<PathBuf>,
    extraction_setting: Value,
}

impl Layer for ServerConfiguration {
    type Layer = InfrastructureLayer;
}

impl From<&Setting> for ServerConfiguration {
    fn from(setting: &Setting) -> Self {
        let style_sheet = setting.style_sheet().to_string_lossy();
        let extraction_setting = match setting.lint_scope() {
            LintScope::Blocks { .. } => json!({ "configFile": style_sheet }),
            LintScope::Documents => json!({
                "classRegex": setting.class_expressions(),
                "configFile": style_sheet,
            }),
        };
        Self {
            root: setting.root().to_path_buf(),
            languages: setting.languages().clone(),
            server_program: setting.server_program().to_path_buf(),
            maybe_node_program: setting.maybe_node_program().map(Path::to_path_buf),
            extraction_setting,
        }
    }
}

impl ServerConfiguration {
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn languages(&self) -> &BTreeMap<String, String> {
        &self.languages
    }

    pub(crate) fn server_program(&self) -> &Path {
        &self.server_program
    }

    pub(crate) fn compose_command(&self) -> Command {
        let mut command = match &self.maybe_node_program {
            Some(node_program) => {
                let mut command = Command::new(node_program);
                command.arg(&self.server_program);
                command
            }
            None => Command::new(&self.server_program),
        };
        command.arg("--stdio");
        command
    }

    pub(crate) fn compose_server_setting(&self) -> Value {
        json!({
            "includeLanguages": self.languages,
            "experimental": self.extraction_setting,
            "lint": {
                "cssConflict": "warning",
                "invalidApply": "error",
                "invalidScreen": "error",
                "invalidVariant": "error",
                "invalidConfigPath": "error",
                "invalidTailwindDirective": "error",
                "recommendedVariantOrder": "warning"
            },
            "validate": true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use tailwind_linter_application::setting::layer::SettingLayer;

    mod fixture {
        use super::*;

        pub(super) fn setting_layer_factory() -> SettingLayer {
            SettingLayer {
                style_sheet: Some(PathBuf::from("tailwind.css")),
                source_patterns: vec![String::from("*.rs")],
                language_pairs: vec![String::from("rust=html")],
                class_expressions: vec![String::from("x")],
                server_program: Some(PathBuf::from("server")),
                ..SettingLayer::default()
            }
        }
    }

    mod helper {
        use super::*;

        pub(super) fn configuration_factory(setting_layer: SettingLayer) -> ServerConfiguration {
            let setting = Setting::try_from(setting_layer).unwrap();
            ServerConfiguration::from(&setting)
        }
    }

    #[test]
    fn the_server_extracts_the_classes_of_documents() {
        let setting_layer = fixture::setting_layer_factory();

        let configuration = helper::configuration_factory(setting_layer);

        let server_setting = configuration.compose_server_setting();
        assert_eq!(
            server_setting["includeLanguages"],
            json!({ "rust": "html" })
        );
        let expectation = json!({ "classRegex": ["x"], "configFile": "tailwind.css" });
        assert_eq!(server_setting["experimental"], expectation);
        assert_eq!(server_setting["lint"]["cssConflict"], "warning");
    }

    #[test]
    fn the_server_extracts_nothing_of_blocks() {
        let setting_layer = SettingLayer {
            container_expression: Some(String::from("y")),
            ..fixture::setting_layer_factory()
        };

        let configuration = helper::configuration_factory(setting_layer);

        let server_setting = configuration.compose_server_setting();
        assert_eq!(server_setting["includeLanguages"], json!({}));
        let expectation = json!({ "configFile": "tailwind.css" });
        assert_eq!(server_setting["experimental"], expectation);
    }

    #[test]
    fn a_server_starts_with_its_own_program() {
        let configuration = helper::configuration_factory(fixture::setting_layer_factory());

        let command = configuration.compose_command();

        let args: Vec<&OsStr> = command.get_args().collect();
        assert_eq!(command.get_program(), "server");
        assert_eq!(args, ["--stdio"]);
    }

    #[test]
    fn a_node_program_starts_the_server() {
        let setting_layer = SettingLayer {
            node_program: Some(PathBuf::from("node")),
            ..fixture::setting_layer_factory()
        };
        let configuration = helper::configuration_factory(setting_layer);

        let command = configuration.compose_command();

        let args: Vec<&OsStr> = command.get_args().collect();
        assert_eq!(command.get_program(), "node");
        assert_eq!(args, ["server", "--stdio"]);
    }
}
