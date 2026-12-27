# tw-lint

`tw-lint` lints and fixes the classes of Tailwind CSS in a source tree. Every judgement comes from the
official `tailwindcss-language-server`, which the program starts as a process, so a check in CI and an editor
report the same findings.

A check, the default, reports every finding and fails on any. `--fix` writes every suggestion into the files.
`--resolve` lets a person choose, for every conflict, which of the two classes remains.

## Use it from a flake

```nix
inputs.tw-lint.url = "github:clemenscodes/tw-lint";
```

The package `packages.<system>.default`, also named `tw-lint`, brings the language server on its `PATH`:

```bash
tw-lint \
  --css tailwind.css \
  --source 'crates/**/*.rs' \
  --class-container 'tw!\s*\[' \
  --class-regex '"([^"]*)"'
```

The same options fit into a TOML file for `--config`, and an option wins over the file.

## Classes in a macro

A macro such as `tw!["flex", "items-center", "gap-2"]` takes one class per literal, and at run time they are
**one** list. Tailwind CSS judges a list: `pt-4 pr-4 pb-4 pl-4` becomes `p-4`, and `block flex` is a conflict.
With `--class-container` the program joins the classes of every block into its list, lints the list and writes
it back.

The expression matches the opener of the block alone, `tw!\s*\[`. The program searches the closing bracket
itself, so the brackets in `[[role=button]]:flex` or `[&:has(.x)]:flex` do no harm.

`--fix` writes the suggestions, removes exact duplicates and gives every class a line of its own. It never
decides a conflict, because the choice between two classes changes the design. `--resolve` leaves it to a
person.

Without `--class-container` the server extracts the classes from every file itself, with `--include-lang` and
`--class-regex` as `tailwindCSS.includeLanguages` and `tailwindCSS.experimental.classRegex`.

## The cache

`tw-lint` stores the findings of every class list below `$XDG_CACHE_HOME/tw-lint` or `~/.cache/tw-lint`. The next
run asks the server only about new lists and starts none where nothing is new. Another style sheet, server or
`tw-lint` makes the stored findings void. A project with `@plugin` or `@config` has no cache, and the report says so.
A run without `--class-container` uses no cache.

## Another server or another Node.js

```bash
tw-lint --server /path/to/tailwindcss-language-server ...
tw-lint --node /path/to/node --server /path/to/server.js ...
```

The variable `TW_LINT_SERVER` names a server as well. The server reads the design system from the `tailwindcss`
of the project, where the project has one.

## Work on it

`nix develop` brings every tool. `moon ci --downstream deep --include-relations` is the gate. `CLAUDE.md`
states the rules, `docs` the design, and every crate under `crates` has a book of its own. All options are in
the book of [the program](crates/tailwind_linter/presentation/command_line/README.md).
