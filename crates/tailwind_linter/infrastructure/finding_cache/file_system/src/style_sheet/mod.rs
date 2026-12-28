use crate::error::FindingCacheError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct StyleSheet {
    path: PathBuf,
}

impl Layer for StyleSheet {
    type Layer = InfrastructureLayer;
}

impl From<(&Path, &Path)> for StyleSheet {
    fn from((root, style_sheet): (&Path, &Path)) -> Self {
        let mut path = PathBuf::new();
        for component in root.join(style_sheet).components() {
            match component {
                Component::ParentDir => drop(path.pop()),
                Component::Prefix(_)
                | Component::RootDir
                | Component::CurDir
                | Component::Normal(_) => path.push(component),
            }
        }
        Self { path }
    }
}

impl StyleSheet {
    const DIRECTIVES: [&str; 4] = ["import", "reference", "plugin", "config"];
    const PACKAGE: &str = "tailwindcss";
    const EXTENSION: &str = "css";

    pub(crate) fn try_list_paths(&self) -> Result<BTreeSet<PathBuf>, FindingCacheError> {
        let mut paths = BTreeSet::new();
        let mut next_paths = vec![self.path.clone()];
        while let Some(path) = next_paths.pop() {
            if paths.insert(path.clone()) {
                next_paths.extend(Self::try_list_import_paths(&path)?);
            }
        }
        Ok(paths)
    }

    fn try_list_import_paths(path: &Path) -> Result<Vec<PathBuf>, FindingCacheError> {
        let path = path.to_path_buf();
        if path
            .extension()
            .is_none_or(|extension| extension != Self::EXTENSION)
        {
            let statement = path.display().to_string();
            return Err(FindingCacheError::Import { path, statement });
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => return Err(FindingCacheError::File { path, error }),
        };
        text.match_indices('@')
            .map(|(index, _)| &text[index + 1..])
            .filter_map(|statement| {
                Self::maybe_import_name(statement).map(|name| (statement, name))
            })
            .filter_map(|(statement, name)| {
                Self::maybe_import_path(&path, name).map(|outcome| {
                    outcome.ok_or_else(|| {
                        let path = path.clone();
                        let statement = statement.split([';', '\n']).next().unwrap_or(statement);
                        let statement = format!("@{statement}");
                        FindingCacheError::Import { path, statement }
                    })
                })
            })
            .collect()
    }

    fn maybe_import_name(statement: &str) -> Option<&str> {
        let directive_size = Self::DIRECTIVES
            .iter()
            .map(|directive| directive.len())
            .zip(Self::DIRECTIVES)
            .find(|(size, directive)| {
                statement
                    .get(..*size)
                    .is_some_and(|word| word.eq_ignore_ascii_case(directive))
            })
            .map(|(size, _)| size)?;
        let value = statement[directive_size..].trim_start();
        let name = ['"', '\'']
            .into_iter()
            .find_map(|quote| value.strip_prefix(quote)?.split(quote).next());
        Some(name.unwrap_or(""))
    }

    fn maybe_import_path(path: &Path, name: &str) -> Option<Option<PathBuf>> {
        let directory = path.parent().unwrap_or(path);
        let import_path = fs::canonicalize(directory.join(name));
        let style_sheet_name = format!("{name}.{}", Self::EXTENSION);
        match import_path {
            Ok(import_path) if import_path.is_file() => Some(Some(import_path)),
            Ok(_) | Err(_) => {
                let package_import = Path::new(name).starts_with(Self::PACKAGE)
                    && !directory.join(Self::PACKAGE).exists()
                    && !directory.join(style_sheet_name).exists();
                (!package_import).then_some(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    mod helper {
        use super::*;

        pub(super) fn style_sheet_factory(text: &str) -> TempDir {
            let temp_dir = TempDir::new().unwrap();
            fs::create_dir(temp_dir.path().join("src")).unwrap();
            fs::write(temp_dir.path().join("src/a.css"), text).unwrap();
            temp_dir
        }

        pub(super) fn list_paths(temp_dir: &TempDir) -> Result<Vec<PathBuf>, FindingCacheError> {
            let root = fs::canonicalize(temp_dir.path()).unwrap();
            let style_sheet = StyleSheet::from((root.as_path(), Path::new("src/../src/a.css")));
            style_sheet.try_list_paths().map(|paths| {
                paths
                    .iter()
                    .map(|path| path.strip_prefix(&root).unwrap().to_path_buf())
                    .collect()
            })
        }
    }

    #[test]
    fn a_style_sheet_lists_every_import_below_it() {
        let text = concat!(
            r#"@import "tailwindcss" source(none); @import 'tailwindcss/theme.css';"#,
            r#"@import "b.css"; @reference "../c.css"; @source "./src/**/*.rs";"#,
        );
        let temp_dir = helper::style_sheet_factory(text);
        fs::write(temp_dir.path().join("src/b.css"), r#"@IMPORT "./a.css";"#).unwrap();
        fs::write(temp_dir.path().join("c.css"), "").unwrap();

        let paths = helper::list_paths(&temp_dir).unwrap();

        assert_eq!(
            paths,
            ["c.css", "src/a.css", "src/b.css"].map(PathBuf::from)
        );
    }

    #[test]
    fn an_import_no_file_answers_is_an_error() {
        let texts = [
            r#"@plugin "@tailwindcss/typography""#,
            r#"@import "./absent.css""#,
            r#"@import url("a.css")"#,
        ];

        let errors = texts.map(|text| {
            let temp_dir = helper::style_sheet_factory(text);
            helper::list_paths(&temp_dir).unwrap_err().to_string()
        });

        assert!(errors[0].ends_with(&format!("not usable with `{}`", texts[0])));
        assert!(errors[1].ends_with(&format!("not usable with `{}`", texts[1])));
        assert!(errors[2].ends_with(&format!("not usable with `{}`", texts[2])));
    }

    #[test]
    fn a_file_beside_the_style_sheet_wins_over_the_package() {
        let temp_dir = helper::style_sheet_factory(r#"@import "tailwindcss""#);
        fs::write(temp_dir.path().join("src/tailwindcss.css"), "").unwrap();

        let outcome = helper::list_paths(&temp_dir);

        assert!(outcome.is_err());
    }

    #[test]
    fn a_configuration_in_another_language_is_an_error() {
        let temp_dir = helper::style_sheet_factory(r#"@config "./a.js""#);
        fs::write(temp_dir.path().join("src/a.js"), "").unwrap();

        let outcome = helper::list_paths(&temp_dir);

        assert!(
            outcome
                .unwrap_err()
                .to_string()
                .contains("a.js: not usable")
        );
    }

    #[test]
    fn an_absent_style_sheet_is_an_error() {
        let style_sheet = StyleSheet::from((Path::new("/absent"), Path::new("a.css")));

        let outcome = style_sheet.try_list_paths();

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("cache: /absent/a.css: "));
    }
}
