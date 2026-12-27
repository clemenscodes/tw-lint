pub mod configuration;

mod document;
mod error;
mod program;
mod revision;
mod style_sheet;

pub use error::FindingCacheError;
pub use revision::Revision;

use crate::configuration::CacheConfiguration;
use crate::document::CacheDocument;
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use tailwind_linter_application::finding_cache::FindingCache as FindingCachePort;
use tailwind_linter_application::finding_cache::index::FindingIndex;
use tempfile::NamedTempFile;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FindingCache {
    configuration: CacheConfiguration,
}

impl Layer for FindingCache {
    type Layer = InfrastructureLayer;
}

impl Adapter for FindingCache {}

impl Port for FindingCache {}

impl DrivenPort for FindingCache {}

impl From<CacheConfiguration> for FindingCache {
    fn from(configuration: CacheConfiguration) -> Self {
        Self { configuration }
    }
}

impl FindingCache {
    fn try_compose_path(&self) -> Result<PathBuf, FindingCacheError> {
        let directory = self
            .configuration
            .maybe_directory()
            .ok_or(FindingCacheError::DirectoryAbsence)?;
        let root = self.configuration.try_resolve_root()?;
        let style_sheet = self.configuration.style_sheet().as_os_str().as_bytes();
        let source_patterns = self.configuration.source_patterns();
        let texts = [root.as_os_str().as_bytes(), style_sheet]
            .into_iter()
            .chain(source_patterns.iter().map(String::as_bytes));
        let file_name = format!("{}.json", Revision::digest_texts(texts));
        Ok(directory.join(file_name))
    }

    fn try_replace_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let directory = path.parent().unwrap_or(path);
        fs::create_dir_all(directory)
            .and_then(|()| NamedTempFile::new_in(directory))
            .and_then(|temp_file| fs::write(temp_file.path(), bytes).map(|()| temp_file))
            .and_then(|temp_file| temp_file.persist(path).map_err(io::Error::from))
            .map(drop)
    }
}

impl FindingCachePort for FindingCache {
    type FindingCacheError = FindingCacheError;
    type Revision = Revision;

    fn try_compute_revision(&self) -> Result<Self::Revision, Self::FindingCacheError> {
        self.try_compose_path()
            .and_then(|_| Revision::try_from(&self.configuration))
    }

    fn try_read_findings(
        &self,
        revision: &Self::Revision,
    ) -> Result<FindingIndex, Self::FindingCacheError> {
        let path = self.try_compose_path()?;
        match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<CacheDocument>(&bytes)
                .map(|cache_document| cache_document.select_findings(revision))
                .map_err(|error| FindingCacheError::Syntax { path, error }),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(FindingIndex::default()),
            Err(error) => Err(FindingCacheError::File { path, error }),
        }
    }

    fn try_write_findings(
        &self,
        revision: &Self::Revision,
        findings: &FindingIndex,
    ) -> Result<(), Self::FindingCacheError> {
        let next_revision = self.try_compute_revision()?;
        if next_revision != *revision {
            return Err(FindingCacheError::RevisionChange);
        }
        self.try_compose_path().and_then(|path| {
            let cache_document = CacheDocument::from((revision, findings));
            serde_json::to_vec(&cache_document)
                .map_err(io::Error::from)
                .and_then(|bytes| Self::try_replace_file(&path, &bytes))
                .map_err(|error| FindingCacheError::File { path, error })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use tailwind_linter_application::setting::Setting;
    use tailwind_linter_application::setting::layer::SettingLayer;
    use tailwind_linter_core_class::list::ClassList;
    use tailwind_linter_core_class::list::replacement::Replacement;
    use tailwind_linter_core_finding::Finding;
    use tailwind_linter_core_finding::conflict::tests::fixture::conflict_factory;
    use tailwind_linter_core_finding::suggestion::Suggestion;
    use tempfile::TempDir;

    mod helper {
        use super::*;

        pub(super) fn temp_dir_factory() -> TempDir {
            let temp_dir = TempDir::new().unwrap();
            fs::write(temp_dir.path().join("a.css"), r#"@import "tailwindcss";"#).unwrap();
            temp_dir
        }

        pub(super) fn setting_layer_factory(temp_dir: &TempDir) -> SettingLayer {
            SettingLayer {
                root: Some(temp_dir.path().to_path_buf()),
                style_sheet: Some(PathBuf::from("a.css")),
                source_patterns: vec![String::from("*.rs")],
                server_program: Some(PathBuf::from("sh")),
                ..SettingLayer::default()
            }
        }

        pub(super) fn finding_cache_factory(
            setting_layer: SettingLayer,
            directory: &Path,
        ) -> FindingCache {
            let setting = Setting::try_from(setting_layer).unwrap();
            let maybe_directory = Some(directory.to_path_buf());
            FindingCache::from(CacheConfiguration::from((&setting, maybe_directory)))
        }

        pub(super) fn finding_index_factory() -> FindingIndex {
            let replacement = Replacement::from((0..8, String::from("w-full")));
            let suggestion = Suggestion::from((String::from("a statement"), replacement));
            let conflict = conflict_factory("block", "flex");
            let findings = vec![
                Finding::Suggestion { suggestion },
                Finding::Conflict { conflict },
            ];
            let list_findings = [
                (ClassList::from("w-[100%] block flex"), findings),
                (ClassList::from("gap-2"), Vec::new()),
            ];
            FindingIndex::from_iter(list_findings)
        }
    }

    #[test]
    fn the_findings_of_a_revision_read_back() {
        let temp_dir = helper::temp_dir_factory();
        let setting_layer = helper::setting_layer_factory(&temp_dir);
        let finding_cache = helper::finding_cache_factory(
            setting_layer,
            &temp_dir.path().join("cache/a"),
        );
        let findings = helper::finding_index_factory();
        let revision = finding_cache.try_compute_revision().unwrap();
        let first_findings = finding_cache.try_read_findings(&revision).unwrap();

        finding_cache
            .try_write_findings(&revision, &findings)
            .unwrap();

        assert_eq!(first_findings, FindingIndex::default());
        assert_eq!(
            finding_cache.try_read_findings(&revision).unwrap(),
            findings
        );
    }

    #[test]
    fn every_input_of_the_server_changes_the_revision() {
        let temp_dir = helper::temp_dir_factory();
        let path = temp_dir.path();
        let setting_layer = helper::setting_layer_factory(&temp_dir);
        let finding_cache = helper::finding_cache_factory(
            setting_layer.clone(),
            &path.join("cache"),
        );
        let next_setting_layer = SettingLayer {
            node_program: Some(PathBuf::from("sh")),
            server_program: Some(path.join("a.css")),
            ..setting_layer
        };
        let next_finding_cache = helper::finding_cache_factory(
            next_setting_layer,
            &path.join("cache"),
        );
        let first_revision = finding_cache.try_compute_revision().unwrap();
        finding_cache
            .try_write_findings(&first_revision, &helper::finding_index_factory())
            .unwrap();

        fs::write(path.join("a.css"), r#"@import "tailwindcss" source(none);"#).unwrap();

        let next_revision = finding_cache.try_compute_revision().unwrap();
        let next_findings = finding_cache.try_read_findings(&next_revision).unwrap();
        fs::create_dir_all(path.join("node_modules/tailwindcss")).unwrap();
        fs::write(path.join("node_modules/tailwindcss/package.json"), "{}").unwrap();
        let package_revision = finding_cache.try_compute_revision().unwrap();
        let program_revision = next_finding_cache.try_compute_revision().unwrap();
        let revisions = [
            first_revision,
            next_revision,
            package_revision,
            program_revision,
        ];
        let mut digest_texts = revisions.map(|revision| revision.to_string()).to_vec();
        digest_texts.sort();
        digest_texts.dedup();
        assert_eq!(next_findings, FindingIndex::default());
        assert_eq!(digest_texts.len(), 4);
    }

    #[test]
    fn a_change_during_the_inspection_writes_nothing() {
        let temp_dir = helper::temp_dir_factory();
        let setting_layer = helper::setting_layer_factory(&temp_dir);
        let finding_cache = helper::finding_cache_factory(
            setting_layer,
            &temp_dir.path().join("cache"),
        );
        let revision = finding_cache.try_compute_revision().unwrap();
        fs::write(temp_dir.path().join("a.css"), "").unwrap();

        let outcome = finding_cache.try_write_findings(&revision, &FindingIndex::default());

        let text = outcome.unwrap_err().to_string();
        assert!(text.ends_with("changed during the inspection"));
        assert!(!temp_dir.path().join("cache").exists());
    }

    #[test]
    fn an_absent_input_is_an_error() {
        let temp_dir = helper::temp_dir_factory();
        let setting_layer = helper::setting_layer_factory(&temp_dir);
        let setting = Setting::try_from(setting_layer.clone()).unwrap();
        let first_cache_configuration = CacheConfiguration::from((&setting, None));
        let revision = Revision::try_from(&first_cache_configuration).unwrap();
        let setting_layers = [
            SettingLayer {
                root: Some(PathBuf::from("/absent")),
                ..setting_layer.clone()
            },
            SettingLayer {
                style_sheet: Some(PathBuf::from("absent.css")),
                ..setting_layer.clone()
            },
            SettingLayer {
                server_program: Some(PathBuf::from("absent-program")),
                ..setting_layer.clone()
            },
            SettingLayer {
                server_program: Some(PathBuf::from("/absent/program")),
                ..setting_layer
            },
        ];

        let errors = setting_layers.map(|setting_layer| {
            let finding_cache = helper::finding_cache_factory(setting_layer, temp_dir.path());
            let text = Revision::try_from(&finding_cache.configuration)
                .unwrap_err()
                .to_string();
            let error_text = finding_cache
                .try_compute_revision()
                .unwrap_err()
                .to_string();
            assert_eq!(error_text, text);
            text
        });

        assert!(errors[0].starts_with("cache: /absent: "));
        assert!(errors[1].contains("absent.css: "));
        assert!(errors[2].starts_with("cache: no program absent-program"));
        assert!(errors[3].starts_with("cache: /absent/program: "));
        let finding_cache = FindingCache::from(first_cache_configuration);
        assert!(finding_cache.try_read_findings(&revision).is_err());
        let findings = FindingIndex::default();
        assert!(
            finding_cache
                .try_write_findings(&revision, &findings)
                .is_err()
        );
        let text = finding_cache
            .try_compute_revision()
            .unwrap_err()
            .to_string();
        assert!(text.starts_with("cache: neither XDG_CACHE_HOME nor HOME"));
    }

    #[test]
    fn a_file_that_is_no_cache_is_an_error() {
        let temp_dir = helper::temp_dir_factory();
        let directory = temp_dir.path().join("cache");
        let setting_layer = helper::setting_layer_factory(&temp_dir);
        let finding_cache = helper::finding_cache_factory(setting_layer.clone(), &directory);
        let revision = finding_cache.try_compute_revision().unwrap();
        let findings = helper::finding_index_factory();
        finding_cache
            .try_write_findings(&revision, &findings)
            .unwrap();
        let path = finding_cache.try_compose_path().unwrap();
        fs::write(&path, "{").unwrap();

        let outcome = finding_cache.try_read_findings(&revision);

        assert!(outcome.unwrap_err().to_string().contains("EOF"));
        finding_cache
            .try_write_findings(&revision, &findings)
            .unwrap();
        assert_eq!(
            finding_cache.try_read_findings(&revision).unwrap(),
            findings
        );
        fs::remove_file(&path).unwrap();
        symlink(&path, &path).unwrap();
        assert!(finding_cache.try_read_findings(&revision).is_err());
        let last_finding_cache = helper::finding_cache_factory(
            setting_layer,
            &temp_dir.path().join("a.css"),
        );
        assert!(
            last_finding_cache
                .try_write_findings(&revision, &findings)
                .is_err()
        );
    }
}
