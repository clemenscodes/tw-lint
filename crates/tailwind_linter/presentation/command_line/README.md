# tailwind_linter_presentation_command_line

The program `tw-lint`. It composes the setting from the options, the file of `--config` and the environment,
plugs the adapters into the ports and dispatches one `Lint`. Its tests reach the real language server, so the default filter of
`.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p tailwind_linter_presentation_command_line`.
The variable `TW_LINT_SERVER` names the server, and the dev shell sets it.

## The book

- [The arguments](docs/arguments/README.md)
- [The environment](docs/environment/README.md)
- [The exit code](docs/exit_code/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
