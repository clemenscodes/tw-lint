# tailwind_linter_infrastructure_dialogue_terminal

The adapter of the port `Dialogue` for a terminal. It is generic over its input and its output, so its tests
need no terminal.

The tests are pure unit tests: `cargo nextest run --profile debug -p tailwind_linter_infrastructure_dialogue_terminal`.

## The book

- [The dialogue](docs/dialogue/README.md)
- [The palette](docs/palette/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
