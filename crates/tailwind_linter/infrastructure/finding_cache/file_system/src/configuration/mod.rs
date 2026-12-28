use crate::error::FindingCacheError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fs;
use std::path::{Path, PathBuf};
use tailwind_linter_application::setting::Setting;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CacheConfiguration {
    maybe_directory: Option<PathBuf>,
    root: PathBuf,
    style_sheet: PathBuf,
    source_patterns: Vec<String>,
    server_program: PathBuf,
    maybe_node_program: Option<PathBuf>,
}

impl Layer for CacheConfiguration {
    type Layer = InfrastructureLayer;
}

impl From<(&Setting, Option<PathBuf>)> for CacheConfiguration {
    fn from((setting, maybe_directory): (&Setting, Option<PathBuf>)) -> Self {
        Self {
            maybe_directory,
            root: setting.root().to_path_buf(),
            style_sheet: setting.style_sheet().to_path_buf(),
            source_patterns: setting.source_patterns().to_vec(),
            server_program: setting.server_program().to_path_buf(),
            maybe_node_program: setting.maybe_node_program().map(Path::to_path_buf),
        }
    }
}

impl CacheConfiguration {
    pub(crate) fn maybe_directory(&self) -> Option<&Path> {
        self.maybe_directory.as_deref()
    }

    pub(crate) fn try_resolve_root(&self) -> Result<PathBuf, FindingCacheError> {
        fs::canonicalize(&self.root).map_err(|error| {
            let path = self.root.clone();
            FindingCacheError::File { path, error }
        })
    }

    pub(crate) fn style_sheet(&self) -> &Path {
        &self.style_sheet
    }

    pub(crate) fn source_patterns(&self) -> &[String] {
        &self.source_patterns
    }

    pub(crate) fn server_program(&self) -> &Path {
        &self.server_program
    }

    pub(crate) fn maybe_node_program(&self) -> Option<&Path> {
        self.maybe_node_program.as_deref()
    }
}
