mod input_file;

use crate::configuration::CacheConfiguration;
use crate::error::FindingCacheError;
use crate::program::Program;
use crate::revision::input_file::InputFile;
use crate::style_sheet::StyleSheet;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::env;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Revision {
    digest_text: String,
    modification_times: Vec<SystemTime>,
}

impl Layer for Revision {
    type Layer = InfrastructureLayer;
}

impl Revision {
    const PACKAGE_FILES: [&str; 2] = ["node_modules/tailwindcss/package.json", ".pnp.cjs"];

    pub(crate) fn digest_texts<'text>(texts: impl IntoIterator<Item = &'text [u8]>) -> String {
        let mut digest = Sha256::new();
        for text in texts {
            digest.update(text.len().to_string());
            digest.update(" ");
            digest.update(text);
        }
        digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn list_package_paths(root: &Path, style_sheet_paths: &BTreeSet<PathBuf>) -> BTreeSet<PathBuf> {
        style_sheet_paths
            .iter()
            .flat_map(|path| path.ancestors().skip(1))
            .chain(root.ancestors())
            .flat_map(|directory| {
                Self::PACKAGE_FILES.map(|package_file| directory.join(package_file))
            })
            .filter(|path| path.exists())
            .collect()
    }
}

impl TryFrom<&CacheConfiguration> for Revision {
    type Error = FindingCacheError;

    fn try_from(configuration: &CacheConfiguration) -> Result<Self, Self::Error> {
        let root = configuration.try_resolve_root()?;
        let style_sheet = StyleSheet::from((root.as_path(), configuration.style_sheet()));
        let style_sheet_paths = style_sheet.try_list_paths()?;
        let package_paths = Self::list_package_paths(&root, &style_sheet_paths);
        let server_program = configuration.server_program();
        let program_paths = match configuration.maybe_node_program() {
            Some(node_program) => Program::from(node_program)
                .try_resolve_path()
                .map(|node_path| vec![node_path, server_program.to_path_buf()]),
            None => Program::from(server_program)
                .try_resolve_path()
                .map(|server_path| vec![server_path]),
        }
        .and_then(|program_paths| {
            env::current_exe()
                .map(|path| [program_paths, vec![path]].concat())
                .map_err(FindingCacheError::from)
        })?;
        let mut texts = Vec::new();
        let mut modification_times = Vec::new();
        for path in program_paths
            .into_iter()
            .chain(style_sheet_paths)
            .chain(package_paths)
        {
            let input_file = InputFile::try_from(path)?;
            texts.push(input_file.path_bytes().to_vec());
            texts.push(input_file.bytes().to_vec());
            modification_times.push(input_file.modification_time());
        }
        let digest_text = Self::digest_texts(texts.iter().map(Vec::as_slice));
        Ok(Self {
            digest_text,
            modification_times,
        })
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.digest_text)
    }
}
