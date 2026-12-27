# tailwind_linter_infrastructure_finding_cache_file_system

The adapter of the port `FindingCache` for the file system. It stores the findings of every class list of a
project in one file and returns them as long as nothing they depend on has changed. Its tests reach the file
system, so the default filter of `.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p tailwind_linter_infrastructure_finding_cache_file_system`.

## The book

- [The finding cache](docs/finding_cache/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
