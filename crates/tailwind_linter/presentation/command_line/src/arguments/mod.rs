use clap::Parser;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::path::PathBuf;
use tailwind_linter_application::lint::Lint;
use tailwind_linter_application::lint::mode::LintMode;
use tailwind_linter_application::lint::scope::LintScope;
use tailwind_linter_application::setting::Setting;
use tailwind_linter_application::setting::layer::SettingLayer;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Parser)]
#[command(
    name = "tw-lint",
    about = "Lints and fixes Tailwind CSS classes through the official language server"
)]
pub(crate) struct Arguments {
    #[arg(
        long = "config",
        value_name = "CONFIG",
        help = "A TOML file with the values of these options. An option wins over the file"
    )]
    maybe_configuration_path: Option<PathBuf>,
    #[arg(
        long = "root",
        value_name = "ROOT",
        help = "The root of the source tree [default: .]"
    )]
    maybe_root: Option<PathBuf>,
    #[arg(
        long = "css",
        value_name = "CSS",
        help = "The style sheet Tailwind CSS starts from"
    )]
    maybe_style_sheet: Option<PathBuf>,
    #[arg(
        long = "source",
        value_name = "SOURCE",
        help = "A glob below the root for the files to lint"
    )]
    source_patterns: Vec<String>,
    #[arg(
        long = "include-lang",
        value_name = "INCLUDE_LANG",
        help = "A language and the one the server reads it as, such as rust=html"
    )]
    language_pairs: Vec<String>,
    #[arg(
        long = "class-regex",
        value_name = "CLASS_REGEX",
        help = "A regex whose first group is a class or a class list"
    )]
    class_expressions: Vec<String>,
    #[arg(
        long = "class-container",
        value_name = "CLASS_CONTAINER",
        help = r"A regex for the opener of a class block, such as `tw!\s*\[`. The classes of a block form one list"
    )]
    maybe_container_expression: Option<String>,
    #[arg(
        long = "server",
        value_name = "SERVER",
        help = "The language server [env: TW_LINT_SERVER]"
    )]
    maybe_server_program: Option<PathBuf>,
    #[arg(
        long = "node",
        value_name = "NODE",
        help = "A Node.js program that runs the language server"
    )]
    maybe_node_program: Option<PathBuf>,
    #[arg(long = "fix", help = "Writes every suggestion into the files")]
    fix: bool,
    #[arg(
        long = "resolve",
        help = "Lets you choose, for every conflict, which of the two classes remains"
    )]
    resolution: bool,
}

impl Layer for Arguments {
    type Layer = PresentationLayer;
}

impl Arguments {
    pub(crate) fn maybe_configuration_path(&self) -> Option<&PathBuf> {
        self.maybe_configuration_path.as_ref()
    }

    pub(crate) fn setting_layer(&self) -> SettingLayer {
        SettingLayer {
            root: self.maybe_root.clone(),
            style_sheet: self.maybe_style_sheet.clone(),
            source_patterns: self.source_patterns.clone(),
            language_pairs: self.language_pairs.clone(),
            class_expressions: self.class_expressions.clone(),
            container_expression: self.maybe_container_expression.clone(),
            server_program: self.maybe_server_program.clone(),
            node_program: self.maybe_node_program.clone(),
        }
    }

    pub(crate) fn compose_lint(&self, setting: &Setting) -> Lint {
        let lint_scope = setting.lint_scope().clone();
        let lint_mode = match (&lint_scope, self.resolution, self.fix) {
            (LintScope::Blocks { .. }, true, _) => LintMode::Resolution,
            (LintScope::Documents, true, true) | (_, false, true) => LintMode::Fix,
            (LintScope::Documents, true, false) | (_, false, false) => LintMode::Check,
        };
        Lint::from((lint_mode, lint_scope))
    }
}
