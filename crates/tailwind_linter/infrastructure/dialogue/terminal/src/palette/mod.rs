pub mod style;

use crate::palette::style::Style;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt::Display;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Palette {
    Color,
    Monochrome,
}

impl Layer for Palette {
    type Layer = InfrastructureLayer;
}

impl Palette {
    const RESET_CODE: &str = "\u{1b}[0m";

    pub(crate) fn compute_style_code(&self, style: Style) -> &'static str {
        match (self, style) {
            (Self::Color, Style::Emphasis) => "\u{1b}[1m",
            (Self::Color, Style::Detail) => "\u{1b}[2m",
            (Self::Color, Style::Danger) => "\u{1b}[31m",
            (Self::Color, Style::Caution) => "\u{1b}[33m",
            (Self::Monochrome, _) => "",
        }
    }

    pub(crate) fn paint_text(&self, style: Style, text: impl Display) -> String {
        let style_code = self.compute_style_code(style);
        let reset_code = match self {
            Self::Color => Self::RESET_CODE,
            Self::Monochrome => "",
        };
        format!("{style_code}{text}{reset_code}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_palette_with_colors_paints_every_style() {
        let styles = [
            Style::Emphasis,
            Style::Detail,
            Style::Danger,
            Style::Caution,
        ];

        let texts = styles.map(|style| Palette::Color.paint_text(style, "a"));

        let expectation = ["1", "2", "31", "33"].map(|code| format!("\u{1b}[{code}ma\u{1b}[0m"));
        assert_eq!(texts, expectation);
    }

    #[test]
    fn a_monochrome_palette_leaves_the_text_alone() {
        let palette = Palette::Monochrome;

        let text = palette.paint_text(Style::Danger, "a");

        assert_eq!(text, "a");
    }
}
