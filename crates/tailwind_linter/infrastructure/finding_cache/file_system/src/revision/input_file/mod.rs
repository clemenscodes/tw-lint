use crate::error::FindingCacheError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct InputFile {
    canonical_path: PathBuf,
    bytes: Vec<u8>,
    modification_time: SystemTime,
}

impl Layer for InputFile {
    type Layer = InfrastructureLayer;
}

impl InputFile {
    pub(crate) fn path_bytes(&self) -> &[u8] {
        self.canonical_path.as_os_str().as_bytes()
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn modification_time(&self) -> SystemTime {
        self.modification_time
    }

    fn try_read_modification_time(path: &Path) -> io::Result<SystemTime> {
        fs::metadata(path).and_then(|metadata| metadata.modified())
    }
}

impl TryFrom<PathBuf> for InputFile {
    type Error = FindingCacheError;

    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        fs::canonicalize(&path)
            .and_then(|canonical_path| {
                Self::try_read_modification_time(&path).and_then(|modification_time| {
                    fs::read(&path).map(|bytes| Self {
                        canonical_path,
                        bytes,
                        modification_time,
                    })
                })
            })
            .map_err(|error| FindingCacheError::File { path, error })
    }
}
