mod error;

use crate::adapters::Adapters;
use crate::arguments::Arguments;
use crate::command_line::error::CommandLineError;
use crate::environment::Environment;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::io::{BufRead, Write};
use std::process::ExitCode;
use tailwind_linter_application::linter::Linter;
use tailwind_linter_application::linter::verdict::Verdict;
use tailwind_linter_application::setting::Setting;
use tailwind_linter_application::setting::layer::SettingLayer;
use tailwind_linter_application::setting::source::SettingSource as SettingSourcePort;
use tailwind_linter_infrastructure_dialogue_terminal::Dialogue;
use tailwind_linter_infrastructure_setting_source_toml::SettingSource;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct CommandLine {
    arguments: Arguments,
    environment: Environment,
}

impl Layer for CommandLine {
    type Layer = PresentationLayer;
}

impl From<(Arguments, Environment)> for CommandLine {
    fn from((arguments, environment): (Arguments, Environment)) -> Self {
        Self {
            arguments,
            environment,
        }
    }
}

impl CommandLine {
    pub(crate) fn respond_exit_code(
        &self,
        input: impl BufRead,
        output: impl Write,
        mut error_output: impl Write,
    ) -> ExitCode {
        match self.try_lint_sources(input, output) {
            Ok(Verdict::Acceptance) => ExitCode::SUCCESS,
            Ok(Verdict::Violation) => ExitCode::FAILURE,
            Err(error) => {
                let error_text = format!("Error: {error}\n");
                error_output
                    .write_all(error_text.as_bytes())
                    .map_or(ExitCode::FAILURE, |()| ExitCode::FAILURE)
            }
        }
    }

    fn try_read_setting_layer(&self) -> Result<SettingLayer, CommandLineError> {
        self.arguments
            .maybe_configuration_path()
            .cloned()
            .map(SettingSource::from)
            .map_or(Ok(SettingLayer::default()), |setting_source| {
                setting_source.try_read_setting_layer()
            })
            .map_err(CommandLineError::from)
    }

    fn try_compose_setting(&self) -> Result<Setting, CommandLineError> {
        self.try_read_setting_layer()
            .map(|setting_layer| {
                self.arguments.setting_layer() | setting_layer | self.environment.setting_layer()
            })
            .and_then(|setting_layer| {
                Setting::try_from(setting_layer).map_err(CommandLineError::from)
            })
    }

    fn try_lint_sources(
        &self,
        input: impl BufRead,
        output: impl Write,
    ) -> Result<Verdict, CommandLineError> {
        self.try_compose_setting().and_then(|setting| {
            let lint = self.arguments.compose_lint(&setting);
            let dialogue = Dialogue::from((input, output, self.environment.palette()));
            let maybe_cache_directory = self.environment.maybe_cache_directory();
            let adapters = Adapters::from((&setting, maybe_cache_directory, dialogue));
            let linter = Linter::from(adapters);
            linter
                .dispatch_command(lint)
                .map_err(CommandLineError::from)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::tests::fixture::environment_factory;
    use clap::Parser;
    use std::fs;
    use std::io::Cursor;
    use std::path::Path;
    use tempfile::TempDir;

    const BLOCK_ARGUMENTS: [&str; 4] = [
        "--class-container",
        r"tw!\s*\[",
        "--class-regex",
        r#""([^"]*)""#,
    ];

    const DOCUMENT_ARGUMENTS: [&str; 6] = [
        "--include-lang",
        "rust=html",
        "--class-regex",
        r"tw!\s*\[([^\]]*)\]",
        "--class-regex",
        r#""([^"]*)""#,
    ];

    #[derive(Clone, Debug, PartialEq)]
    struct Reaction {
        exit_code: ExitCode,
        output: String,
        error_output: String,
    }

    mod helper {
        use super::*;

        pub(super) fn source_tree_factory(text: &str) -> TempDir {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
            let style_sheet = fs::read_to_string(path.join("tailwind.css")).unwrap();
            let temp_dir = TempDir::new().unwrap();
            fs::write(temp_dir.path().join("tailwind.css"), style_sheet).unwrap();
            fs::write(temp_dir.path().join("a.rs"), text).unwrap();
            temp_dir
        }

        pub(super) fn read_source(temp_dir: &TempDir) -> String {
            fs::read_to_string(temp_dir.path().join("a.rs")).unwrap()
        }

        pub(super) fn dispatch_arguments(
            cache_home: &Path,
            arguments: &[&str],
            answers: &str,
        ) -> Reaction {
            let program = ["tw-lint"];
            let arguments = Arguments::parse_from(program.iter().chain(arguments));
            let command_line = CommandLine::from((arguments, environment_factory(cache_home)));
            let input = Cursor::new(String::from(answers));
            let mut output = Vec::new();
            let mut error_output = Vec::new();
            let exit_code = command_line.respond_exit_code(input, &mut output, &mut error_output);
            Reaction {
                exit_code,
                output: String::from_utf8(output).unwrap(),
                error_output: String::from_utf8(error_output).unwrap(),
            }
        }

        pub(super) fn lint_source(
            temp_dir: &TempDir,
            arguments: &[&str],
            answers: &str,
        ) -> Reaction {
            let root = temp_dir.path().to_str().unwrap();
            let root_arguments = ["--root", root, "--css", "tailwind.css", "--source", "*.rs"];
            dispatch_arguments(
                &temp_dir.path().join("cache"),
                &[&root_arguments, arguments].concat(),
                answers,
            )
        }
    }

    #[test]
    fn a_check_reports_the_findings_of_the_real_server() {
        let text = "tw![\"w-[100%]\", \"block\", \"flex\"]";
        let temp_dir = helper::source_tree_factory(text);

        let reaction = helper::lint_source(&temp_dir, &BLOCK_ARGUMENTS, "");

        let expectation = concat!(
            "\na.rs\n",
            "  fix  1  The class `w-[100%]` can be written as `w-full`\n",
            "  conflict  1  block  ⟷  flex\n",
            "\n2 issues  1 fixable  1 conflicts\n",
        );
        assert_eq!(reaction.error_output, "");
        assert_eq!(reaction.output, expectation);
        assert_eq!(reaction.exit_code, ExitCode::FAILURE);
        assert_eq!(helper::read_source(&temp_dir), text);
        assert_eq!(
            fs::read_dir(temp_dir.path().join("cache/tw-lint"))
                .unwrap()
                .count(),
            1
        );
        assert_eq!(
            helper::lint_source(&temp_dir, &BLOCK_ARGUMENTS, ""),
            reaction
        );
    }

    #[test]
    fn a_fix_writes_the_suggestions_of_the_real_server() {
        let temp_dir = helper::source_tree_factory("tw![\"w-[100%]\", \"flex\"]");
        let arguments = [&BLOCK_ARGUMENTS[..], &["--fix"]].concat();

        let reaction = helper::lint_source(&temp_dir, &arguments, "");

        let expectation = "tw![\n    \"w-full\",\n    \"flex\",\n]";
        assert_eq!(reaction.exit_code, ExitCode::SUCCESS);
        assert_eq!(helper::read_source(&temp_dir), expectation);
    }

    #[test]
    fn a_resolution_writes_the_choice_of_the_person() {
        let temp_dir = helper::source_tree_factory("tw![\"block\", \"flex\"]");
        let arguments = [&BLOCK_ARGUMENTS[..], &["--resolve"]].concat();

        let reaction = helper::lint_source(&temp_dir, &arguments, "2\n");

        assert_eq!(reaction.exit_code, ExitCode::SUCCESS);
        let expectation = "✓ removed 1 class(es) across your choices\n";
        assert!(reaction.output.ends_with(expectation));
        let expectation = "tw![\n    \"flex\",\n]";
        assert_eq!(helper::read_source(&temp_dir), expectation);
    }

    #[test]
    fn a_resolution_of_the_real_server_never_empties_a_block() {
        let text = "tw![\"flex\", \"flex\"]; tw![\"block\", \"flex\", \"block\"]";
        let temp_dir = helper::source_tree_factory(text);
        let arguments = [&BLOCK_ARGUMENTS[..], &["--resolve"]].concat();

        let reaction = helper::lint_source(&temp_dir, &arguments, "1\n");

        assert_eq!(reaction.exit_code, ExitCode::SUCCESS);
        let expectation = "✓ removed 3 class(es) across your choices\n";
        assert!(reaction.output.ends_with(expectation));
        let expectation = "tw![\n    \"flex\",\n]; tw![\n    \"block\",\n]";
        assert_eq!(helper::read_source(&temp_dir), expectation);
    }

    #[test]
    fn documents_without_a_container_reach_the_server_themselves() {
        let temp_dir = helper::source_tree_factory("tw![\"w-[100%]\"]");
        let fix_arguments = [&DOCUMENT_ARGUMENTS[..], &["--fix"]].concat();

        let reaction = helper::lint_source(&temp_dir, &DOCUMENT_ARGUMENTS, "");

        let expectation = "a.rs:1:6  The class `w-[100%]`";
        assert!(reaction.output.contains(expectation));
        assert_eq!(reaction.exit_code, ExitCode::FAILURE);
        let fix_reaction = helper::lint_source(&temp_dir, &fix_arguments, "");
        assert_eq!(fix_reaction.exit_code, ExitCode::SUCCESS);
        assert_eq!(helper::read_source(&temp_dir), "tw![\"w-full\"]");
    }

    #[test]
    fn a_configuration_fills_in_for_absent_options() {
        let temp_dir = helper::source_tree_factory("fn main() {}");
        let configuration_path = temp_dir.path().join("tw-lint.toml");
        fs::write(&configuration_path, "css = \"a.css\"\nsource = [\"*.rs\"]").unwrap();
        let configuration = configuration_path.to_str().unwrap();
        let root = temp_dir.path().to_str().unwrap();
        let arguments = ["--config", configuration, "--root", root];
        let arguments = [&arguments[..], &BLOCK_ARGUMENTS].concat();

        let reaction = helper::dispatch_arguments(temp_dir.path(), &arguments, "");

        let expectation = "Error: no class blocks matched --class-container";
        assert_eq!(reaction.exit_code, ExitCode::FAILURE);
        assert!(reaction.error_output.starts_with(expectation));
    }

    #[test]
    fn an_invalid_expression_is_an_error() {
        let temp_dir = helper::source_tree_factory("fn main() {}");
        let argument_list = [["(", "x"], ["x", "("]]
            .map(|[container, class]| ["--class-container", container, "--class-regex", class]);

        let texts = argument_list
            .map(|arguments| helper::lint_source(&temp_dir, &arguments, "").error_output);

        let expectation = "Error: invalid --class-container regex: regex parse error";
        assert!(texts[0].starts_with(expectation));
        let expectation = "Error: invalid --class-regex: regex parse error";
        assert!(texts[1].starts_with(expectation));
    }

    #[test]
    fn an_invalid_setting_is_an_error() {
        let cache_home = Path::new("/absent");
        let argument_list: [&[&str]; 2] = [&[], &["--config", "/absent.toml"]];

        let reactions = argument_list
            .map(|arguments| helper::dispatch_arguments(cache_home, arguments, ""));

        let expectation = "Error: --css (or css in config) is required\n";
        assert_eq!(reactions[0].error_output, expectation);
        assert_eq!(reactions[0].exit_code, ExitCode::FAILURE);
        let expectation = "Error: reading config /absent.toml: ";
        assert!(reactions[1].error_output.starts_with(expectation));
    }
}
