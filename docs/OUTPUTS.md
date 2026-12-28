# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`, and one whose name contains `<core>` is a row for every core.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `compilation-web_assembly-<core>` | check | the core, compiled for a target without the standard library |
| `gates` | check | every gate that judges the tree |
| `clippy` | check | clippy over every target and every feature of the workspace, with every warning refused |
| `licenses` | check | the license of every crate against the list of `deny.toml` |
| `tw-lint` | package | the program, with the language server of Tailwind CSS on its `PATH` |
| `default` | package | the package `tw-lint` |
| `default` | shell | the dev shell `tailwind_linter` |
| `formatter` | formatter | the formatter of `nix fmt` |

Another crate that builds without the standard library adds a row of its own,
`compilation-web_assembly-<name of the crate>`.
