use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::env;
use std::path::PathBuf;
use tailwind_linter_application::setting::layer::SettingLayer;
use tailwind_linter_infrastructure_dialogue_terminal::palette::Palette;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Environment {
    maybe_server_program: Option<PathBuf>,
    monochrome_request: bool,
    color_request: bool,
    terminal_output: bool,
    maybe_cache_home: Option<PathBuf>,
    maybe_home: Option<PathBuf>,
}

impl Layer for Environment {
    type Layer = PresentationLayer;
}

impl From<bool> for Environment {
    fn from(terminal_output: bool) -> Self {
        let color_variables = ["FORCE_COLOR", "CLICOLOR_FORCE"];
        Self {
            maybe_server_program: env::var_os("TW_LINT_SERVER").map(PathBuf::from),
            monochrome_request: env::var_os("NO_COLOR").is_some(),
            color_request: color_variables
                .iter()
                .any(|color_variable| env::var_os(color_variable).is_some()),
            terminal_output,
            maybe_cache_home: env::var_os("XDG_CACHE_HOME").map(PathBuf::from),
            maybe_home: env::var_os("HOME").map(PathBuf::from),
        }
    }
}

impl Environment {
    pub(crate) fn maybe_cache_directory(&self) -> Option<PathBuf> {
        let maybe_home_directory = self.maybe_home.as_ref().map(|home| home.join(".cache"));
        self.maybe_cache_home
            .clone()
            .filter(|cache_home| cache_home.is_absolute())
            .or(maybe_home_directory)
            .map(|cache_home| cache_home.join("tw-lint"))
    }

    pub(crate) fn palette(&self) -> Palette {
        match (
            self.monochrome_request,
            self.color_request | self.terminal_output,
        ) {
            (false, true) => Palette::Color,
            (true, _) | (false, false) => Palette::Monochrome,
        }
    }

    pub(crate) fn setting_layer(&self) -> SettingLayer {
        SettingLayer {
            server_program: self.maybe_server_program.clone(),
            ..SettingLayer::default()
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::Path;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn environment_factory(cache_home: &Path) -> Environment {
            Environment {
                maybe_cache_home: Some(cache_home.to_path_buf()),
                ..Environment::from(false)
            }
        }
    }

    #[test]
    fn the_cache_is_in_the_directory_the_environment_names() {
        let homes = [
            (None, None),
            (None, Some("/home")),
            (Some("a"), Some("/home")),
            (Some("/cache"), Some("/home")),
        ];

        let directories = homes.map(|(maybe_cache_home, maybe_home)| {
            let environment = Environment {
                maybe_cache_home: maybe_cache_home.map(PathBuf::from),
                maybe_home: maybe_home.map(PathBuf::from),
                ..Environment::default()
            };
            environment.maybe_cache_directory()
        });

        let maybe_home_directory = Some(PathBuf::from("/home/.cache/tw-lint"));
        let maybe_cache_directory = Some(PathBuf::from("/cache/tw-lint"));
        let expectation = [
            None,
            maybe_home_directory.clone(),
            maybe_home_directory,
            maybe_cache_directory,
        ];
        assert_eq!(directories, expectation);
    }

    #[test]
    fn a_monochrome_request_wins_over_a_color_request() {
        let environment = Environment {
            monochrome_request: true,
            color_request: true,
            ..Environment::default()
        };

        let palette = environment.palette();

        assert_eq!(palette, Palette::Monochrome);
    }

    #[test]
    fn a_request_or_a_terminal_brings_color() {
        let environments = [
            Environment {
                color_request: true,
                ..Environment::default()
            },
            Environment {
                terminal_output: true,
                ..Environment::default()
            },
            Environment::default(),
        ];

        let palettes = environments.map(|environment| environment.palette());

        let expectation = [Palette::Color, Palette::Color, Palette::Monochrome];
        assert_eq!(palettes, expectation);
    }
}
