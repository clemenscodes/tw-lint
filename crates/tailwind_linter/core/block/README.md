# tailwind_linter_core_block

The domain of the class blocks of a source text, such as `tw!["flex", "gap-2"]`: how a scanner yields them
and how a rewrite changes them. It has no port.

The tests are pure unit tests: `cargo nextest run --profile debug -p tailwind_linter_core_block`.

## The book

- [The scanner](docs/scanner/README.md)
- [The source text](docs/source_text/README.md)
- [The rewrite](docs/rewrite/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
