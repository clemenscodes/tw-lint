# tailwind_linter_infrastructure_source_tree_file_system

The adapter of the port `SourceTree` for the file system. Its tests reach the file system, so the default filter of
`.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p tailwind_linter_infrastructure_source_tree_file_system`.

## The book

- [The source tree](docs/source_tree/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
