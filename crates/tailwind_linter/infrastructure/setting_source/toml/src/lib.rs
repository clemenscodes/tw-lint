mod document;
mod error;

pub use error::SettingSourceError;

use crate::document::Document;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use std::fs;
use std::path::PathBuf;
use tailwind_linter_application::setting::layer::SettingLayer;
use tailwind_linter_application::setting::source::SettingSource as SettingSourcePort;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SettingSource {
    path: PathBuf,
}

impl Layer for SettingSource {
    type Layer = InfrastructureLayer;
}

impl Adapter for SettingSource {}

impl Port for SettingSource {}

impl DrivenPort for SettingSource {}

impl From<PathBuf> for SettingSource {
    fn from(path: PathBuf) -> Self {
        Self { path }
    }
}

impl SettingSourcePort for SettingSource {
    type SettingSourceError = SettingSourceError;

    fn try_read_setting_layer(&self) -> Result<SettingLayer, Self::SettingSourceError> {
        fs::read_to_string(&self.path)
            .map_err(|error| {
                let path = self.path.clone();
                SettingSourceError::File { path, error }
            })
            .and_then(|text| {
                toml::from_str::<Document>(&text)
                    .map(SettingLayer::from)
                    .map_err(|error| SettingSourceError::Syntax { error })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    mod helper {
        use super::*;

        pub(super) fn read_text(
            temp_dir: &TempDir,
            text: &str,
        ) -> Result<SettingLayer, SettingSourceError> {
            let path = temp_dir.path().join("tw-lint.toml");
            fs::write(&path, text).unwrap();
            SettingSource::from(path).try_read_setting_layer()
        }
    }

    #[test]
    fn a_file_yields_every_value_it_names() {
        let temp_dir = TempDir::new().unwrap();
        let text = concat!(
            "root = \"/root\"\n",
            "css = \"tw.css\"\n",
            "source = [\"*.rs\"]\n",
            "include_lang = [\"rust=html\"]\n",
            "class_regex = [\"x\"]\n",
            "class_container = \"y\"\n",
            "server = \"/bin/server\"\n",
            "node = \"/bin/node\"\n",
        );

        let setting_layer = helper::read_text(&temp_dir, text).unwrap();

        let expectation = SettingLayer {
            root: Some(PathBuf::from("/root")),
            style_sheet: Some(PathBuf::from("tw.css")),
            source_patterns: vec![String::from("*.rs")],
            language_pairs: vec![String::from("rust=html")],
            class_expressions: vec![String::from("x")],
            container_expression: Some(String::from("y")),
            server_program: Some(PathBuf::from("/bin/server")),
            node_program: Some(PathBuf::from("/bin/node")),
        };
        assert_eq!(setting_layer, expectation);
    }

    #[test]
    fn an_empty_file_yields_an_empty_layer() {
        let temp_dir = TempDir::new().unwrap();

        let setting_layer = helper::read_text(&temp_dir, "").unwrap();

        assert_eq!(setting_layer, SettingLayer::default());
    }

    #[test]
    fn an_invalid_file_is_an_error() {
        let temp_dir = TempDir::new().unwrap();

        let outcome = helper::read_text(&temp_dir, "css = 3");

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("parsing config toml: "));
    }

    #[test]
    fn an_absent_file_is_an_error() {
        let setting_source = SettingSource::from(PathBuf::from("/absent.toml"));

        let outcome = setting_source.try_read_setting_layer();

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("reading config /absent.toml: "));
    }
}
