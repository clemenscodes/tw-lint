use crate::error::FindingCacheError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Program {
    path: PathBuf,
}

impl Layer for Program {
    type Layer = InfrastructureLayer;
}

impl From<&Path> for Program {
    fn from(path: &Path) -> Self {
        let path = path.to_path_buf();
        Self { path }
    }
}

impl Program {
    const EXECUTION_MODE: u32 = 0o111;

    pub(crate) fn try_resolve_path(&self) -> Result<PathBuf, FindingCacheError> {
        if self.path.components().count() > 1 {
            return Ok(self.path.clone());
        }
        let search_path = env::var_os("PATH").unwrap_or_default();
        env::split_paths(&search_path)
            .map(|directory| directory.join(&self.path))
            .find(|path| {
                fs::metadata(path).is_ok_and(|metadata| {
                    let mode = metadata.permissions().mode();
                    metadata.is_file() && mode & Self::EXECUTION_MODE != 0
                })
            })
            .ok_or_else(|| {
                let path = self.path.clone();
                FindingCacheError::ProgramAbsence { path }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_name_is_a_program_on_the_path() {
        let paths = ["sh", "./sh"].map(Path::new);

        let program_paths = paths.map(|path| Program::from(path).try_resolve_path().unwrap());

        assert!(program_paths[0].is_absolute());
        assert!(program_paths[0].ends_with("sh"));
        assert_eq!(program_paths[1], Path::new("./sh"));
    }

    #[test]
    fn an_absent_program_is_an_error() {
        let program = Program::from(Path::new("absent-program"));

        let outcome = program.try_resolve_path();

        let text = outcome.unwrap_err().to_string();
        assert_eq!(text, "cache: no program absent-program on the PATH");
    }
}
