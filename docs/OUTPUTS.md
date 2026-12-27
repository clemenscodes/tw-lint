# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `gates` | check | every gate that judges the tree |
| `clippy` | check | clippy over every target and every feature of the workspace, with every warning refused |
| `licenses` | check | the license of every crate against the list of `deny.toml` |
| `gates` | package | the program that judges the tree, the coverage and the message of a commit |
| `tw-lint` | package | the program, with the language server of Tailwind CSS on its `PATH` |
| `default` | package | the package `tw-lint` |
| `default` | shell | the dev shell `tailwind_linter` |
| `formatter` | formatter | the formatter of `nix fmt` |

A crate tagged `nostd` adds a row of its own, `compilation-web_assembly-<name of the crate>`.
