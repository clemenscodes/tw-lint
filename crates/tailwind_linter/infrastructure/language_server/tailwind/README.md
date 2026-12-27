# tailwind_linter_infrastructure_language_server_tailwind

The adapter of the port `LanguageServer` for `tailwindcss-language-server`. It starts the server as a process
and exchanges messages of the Language Server Protocol over its standard input and output. Its tests reach the real server, so the default filter of
`.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p tailwind_linter_infrastructure_language_server_tailwind`.
The variable `TW_LINT_SERVER` names the server, and the dev shell sets it.

## The book

- [The session](docs/session/README.md)
- [The class document](docs/class_document/README.md)
- [The source document](docs/source_document/README.md)
- [The diagnostic](docs/diagnostic/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
