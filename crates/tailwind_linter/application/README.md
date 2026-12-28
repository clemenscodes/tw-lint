# tailwind_linter_application

The use cases of the linter and the ports they need. `Linter` answers the command `Lint` through the ports
`Dialogue`, `ExpressionCompiler` with its `Expression`, `FindingCache`, `LanguageServer` with its `Session`, and
`SourceTree`. A `Setting` is resolved from the layers the port `SettingSource` and the command line yield.

The tests are pure unit tests: `cargo nextest run --profile debug -p tailwind_linter_application`.

## The book

- [The lint](docs/lint/README.md)
- [The batch](docs/batch/README.md)
- [The scanner](docs/scanner/README.md)
- [The record](docs/record/README.md)
- [The setting](docs/setting/README.md)
- [The dialogue](docs/dialogue/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
