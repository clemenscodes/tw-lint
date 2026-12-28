mod error;

pub use error::SourceTreeError;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use tailwind_linter_application::setting::Setting;
use tailwind_linter_application::source_tree::SourceTree as SourceTreePort;
use tailwind_linter_application::source_tree::document::SourceDocument;
use tailwind_linter_application::source_tree::path::SourcePath;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceTree {
    root: PathBuf,
    source_patterns: Vec<String>,
}

impl Layer for SourceTree {
    type Layer = InfrastructureLayer;
}

impl Adapter for SourceTree {}

impl Port for SourceTree {}

impl DrivenPort for SourceTree {}

impl From<&Setting> for SourceTree {
    fn from(setting: &Setting) -> Self {
        Self::from((setting.root(), setting.source_patterns()))
    }
}

impl From<(&Path, &[String])> for SourceTree {
    fn from((root, source_patterns): (&Path, &[String])) -> Self {
        Self {
            root: root.to_path_buf(),
            source_patterns: source_patterns.to_vec(),
        }
    }
}

impl SourceTree {
    fn try_list_pattern_paths(pattern: &Path) -> Result<Vec<PathBuf>, SourceTreeError> {
        glob::glob(&pattern.to_string_lossy())
            .map_err(|error| SourceTreeError::Pattern { error })
            .and_then(|paths| {
                paths
                    .collect::<Result<Vec<PathBuf>, glob::GlobError>>()
                    .map_err(|error| SourceTreeError::Entry { error })
            })
    }
}

impl SourceTreePort for SourceTree {
    type SourceTreeError = SourceTreeError;

    fn try_list_paths(&self) -> Result<Vec<SourcePath>, Self::SourceTreeError> {
        let root = fs::canonicalize(&self.root).map_err(|error| {
            let path = self.root.clone();
            SourceTreeError::Root { path, error }
        })?;
        let path_lists: Vec<Vec<PathBuf>> = self
            .source_patterns
            .iter()
            .map(|source_pattern| Self::try_list_pattern_paths(&root.join(source_pattern)))
            .collect::<Result<_, _>>()?;
        let mut distinct_paths = BTreeSet::new();
        let source_paths = path_lists
            .into_iter()
            .flatten()
            .filter(|path| distinct_paths.insert(path.clone()))
            .map(|path| SourcePath::from((root.as_path(), path)))
            .collect();
        Ok(source_paths)
    }

    fn try_read_document(
        &self,
        source_path: &SourcePath,
    ) -> Result<SourceDocument, Self::SourceTreeError> {
        fs::read_to_string(source_path.absolute_path())
            .map(|text| SourceDocument::from((source_path.clone(), text)))
            .map_err(|error| SourceTreeError::from((source_path, error)))
    }

    fn try_write_document(
        &self,
        source_document: &SourceDocument,
    ) -> Result<(), Self::SourceTreeError> {
        let source_path = source_document.source_path();
        fs::write(source_path.absolute_path(), source_document.text())
            .map_err(|error| SourceTreeError::from((source_path, error)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    use tailwind_linter_application::setting::layer::SettingLayer;
    use tempfile::TempDir;

    mod helper {
        use super::*;

        pub(super) fn temp_dir_factory() -> TempDir {
            let temp_dir = TempDir::new().unwrap();
            fs::create_dir(temp_dir.path().join("src")).unwrap();
            fs::write(temp_dir.path().join("src/a.rs"), "a").unwrap();
            fs::write(temp_dir.path().join("src/b.rs"), "b").unwrap();
            temp_dir
        }

        pub(super) fn source_tree_factory(root: &Path, source_patterns: &[&str]) -> SourceTree {
            let source_patterns: Vec<String> = source_patterns
                .iter()
                .map(|source_pattern| String::from(*source_pattern))
                .collect();
            SourceTree::from((root, source_patterns.as_slice()))
        }
    }

    #[test]
    fn a_setting_names_the_root_and_the_patterns() {
        let setting_layer = SettingLayer {
            root: Some(PathBuf::from("/root")),
            style_sheet: Some(PathBuf::from("tailwind.css")),
            source_patterns: vec![String::from("*.rs")],
            ..SettingLayer::default()
        };
        let setting = Setting::try_from(setting_layer).unwrap();

        let source_tree = SourceTree::from(&setting);

        let expectation = helper::source_tree_factory(Path::new("/root"), &["*.rs"]);
        assert_eq!(source_tree, expectation);
    }

    #[test]
    fn a_tree_lists_every_file_of_its_patterns_once() {
        let temp_dir = helper::temp_dir_factory();
        let source_patterns = ["src/*.rs", "**/a.rs"];
        let source_tree = helper::source_tree_factory(temp_dir.path(), &source_patterns);

        let source_paths = source_tree.try_list_paths().unwrap();

        assert_eq!(source_paths.len(), 2);
        assert_eq!(source_paths[0].relative_path(), Path::new("src/a.rs"));
        assert_eq!(source_paths[1].relative_path(), Path::new("src/b.rs"));
    }

    #[test]
    fn a_written_document_reads_back() {
        let temp_dir = helper::temp_dir_factory();
        let source_tree = helper::source_tree_factory(temp_dir.path(), &["src/a.rs"]);
        let source_path = source_tree.try_list_paths().unwrap().remove(0);
        let source_document = SourceDocument::from((source_path.clone(), String::from("c")));

        source_tree.try_write_document(&source_document).unwrap();

        let next_document = source_tree.try_read_document(&source_path).unwrap();
        assert_eq!(next_document, source_document);
    }

    #[test]
    fn an_absent_root_is_an_error() {
        let source_tree = helper::source_tree_factory(Path::new("/absent"), &["*.rs"]);

        let outcome = source_tree.try_list_paths();

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("canonicalizing root /absent: "));
    }

    #[test]
    fn an_invalid_pattern_is_an_error() {
        let temp_dir = helper::temp_dir_factory();
        let source_tree = helper::source_tree_factory(temp_dir.path(), &["a**"]);

        let outcome = source_tree.try_list_paths();

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("invalid --source glob: "));
    }

    #[test]
    fn a_directory_nobody_may_read_is_an_error() {
        let temp_dir = helper::temp_dir_factory();
        let source_path = temp_dir.path().join("src");
        fs::set_permissions(&source_path, Permissions::from_mode(0o0)).unwrap();
        let source_tree = helper::source_tree_factory(temp_dir.path(), &["src/*.rs"]);

        let outcome = source_tree.try_list_paths();

        fs::set_permissions(&source_path, Permissions::from_mode(0o700)).unwrap();
        let text = outcome.unwrap_err().to_string();
        assert!(text.contains("src"));
    }

    #[test]
    fn an_absent_file_is_an_error() {
        let temp_dir = helper::temp_dir_factory();
        let source_tree = helper::source_tree_factory(temp_dir.path(), &[]);
        let absence_path = temp_dir.path().join("absent/a.rs");
        let source_path = SourcePath::from((temp_dir.path(), absence_path.clone()));

        let outcome = source_tree.try_read_document(&source_path);

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with(&format!("{}: ", absence_path.display())));
        let source_document = SourceDocument::from((source_path, String::new()));
        assert!(source_tree.try_write_document(&source_document).is_err());
    }
}
