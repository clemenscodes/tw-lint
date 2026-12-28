# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

tw-lint lints and fixes the classes of Tailwind CSS in any source tree. It is for projects that write their
classes in a language the tools of Tailwind CSS do not know, such as Rust, and that need the same findings
in CI, in a hook and on the command line as in an editor.

## Requirements

- The packages build for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` and `aarch64-apple-darwin`,
  and for `x86_64-apple-darwin` with a nixpkgs that still supports it.
- Every judgement comes from the official language server of Tailwind CSS. The program knows no class.
- The classes of a macro form one list, as they do at run time.
- A check reports every suggestion and every conflict once, and fails on any.
- A fix writes every suggestion and formats every block, and a second fix changes nothing.
- No program decides a conflict. A person chooses, and every choice before the end of the dialogue is written.
- A check that inspects no block is an error, so a wrong expression never passes.
- The memory for sources is bounded for a tree of any size, in the program and in the server. Beside them only
  the distinct class lists and their findings remain.
- A class list the server has inspected is not inspected again until something its findings depend on changes.
  Where that is uncertain, the server inspects it again.
- The program never waits without a limit for an answer of the server. A silent server is an error.
- The options, the fields of the TOML file, the exit codes and the packages `default` and `tw-lint` are stable.

## Approach

The family `crates/tailwind_linter` is the product.

| Layer | What it contains |
|---|---|
| `core` | the class, the finding and the block |
| `application` | the linter, the setting and the ports |
| `infrastructure` | the adapters for the terminal, the regular expressions, the finding cache, the language server, the TOML file and the file system |
| `presentation` | the program `tw-lint` |
