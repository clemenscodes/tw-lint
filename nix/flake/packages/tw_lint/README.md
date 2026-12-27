# tw_lint

The program `tw-lint` of the crate `crates/tailwind_linter/presentation/command_line`, the packages `tw-lint`
and `default` of the flake. crane builds it from the paths `nix/lib/crate_paths` derives for that crate.

The program starts the language server of Tailwind CSS, so the package puts the server of nixpkgs on its
`PATH`. That makes the program work on a machine without a server, and `--server` still names another one.

```
nix build .#tw-lint
./result/bin/tw-lint --help
```
