use domain_driven_design_core::layer::{Layer, PresentationLayer};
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
        }
    }
}

impl Environment {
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
mod tests {
    use super::*;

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
