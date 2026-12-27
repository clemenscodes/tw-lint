# tailwind_linter_infrastructure_setting_source_toml

The adapter of the port `SettingSource` for a TOML file. Its tests reach the file system, so the default filter of
`.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p tailwind_linter_infrastructure_setting_source_toml`.

## The book

- [The document](docs/document/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
