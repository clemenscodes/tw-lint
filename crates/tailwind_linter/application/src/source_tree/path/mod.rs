use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourcePath {
    absolute_path: PathBuf,
    relative_path: PathBuf,
}

impl Layer for SourcePath {
    type Layer = ApplicationLayer;
}

impl SourcePath {
    pub fn absolute_path(&self) -> &Path {
        &self.absolute_path
    }

    pub fn relative_path(&self) -> &Path {
        &self.relative_path
    }
}

impl From<(&Path, PathBuf)> for SourcePath {
    fn from((root, absolute_path): (&Path, PathBuf)) -> Self {
        let relative_path = absolute_path
            .strip_prefix(root)
            .unwrap_or(&absolute_path)
            .to_path_buf();
        Self {
            absolute_path,
            relative_path,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::source_tree::path::SourcePath;
        use std::path::{Path, PathBuf};

        pub fn source_path_factory(relative_path: &str) -> SourcePath {
            let root = Path::new("/root");
            SourcePath::from((root, root.join(PathBuf::from(relative_path))))
        }
    }

    #[test]
    fn a_path_below_the_root_is_relative_to_it() {
        let root = Path::new("/root");
        let absolute_path = PathBuf::from("/root/src/a.rs");

        let source_path = SourcePath::from((root, absolute_path.clone()));

        assert_eq!(source_path.absolute_path(), absolute_path);
        assert_eq!(source_path.relative_path(), Path::new("src/a.rs"));
    }

    #[test]
    fn a_path_outside_the_root_stays_absolute() {
        let absolute_path = PathBuf::from("/tree/a.rs");

        let source_path = SourcePath::from((Path::new("/root"), absolute_path.clone()));

        assert_eq!(source_path.relative_path(), absolute_path);
    }
}
