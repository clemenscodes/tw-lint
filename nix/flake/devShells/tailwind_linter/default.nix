{
  cargo-nextest,
  deadnix,
  formatter,
  gates,
  git,
  jq,
  lib,
  llvmPackages_22,
  mdbook,
  mkShellNoCC,
  moon,
  nil,
  nixfmt,
  rust-formatter,
  rust-language-server,
  rustToolchain,
  shellcheck,
  statix,
  tailwindcss-language-server,
  test-processes,
}:
mkShellNoCC {
  name = "tailwind_linter";

  packages = [
    rust-formatter
    rust-language-server
    cargo-nextest
    jq
    deadnix
    formatter
    gates
    git
    llvmPackages_22.llvm
    mdbook
    moon
    nil
    nixfmt
    rustToolchain
    shellcheck
    statix
  ];

  RUSTFMT = "${rust-formatter}/bin/rustfmt";

  NATIVE_TEST_RUNNER = "${test-processes}/bin/test-processes";

  TW_LINT_SERVER = lib.getExe tailwindcss-language-server;

  shellHook = ''
    git config hook.commit_gate.event commit-msg
    git config hook.commit_gate.command "${gates}/bin/gates commit"
    moon sync > /dev/null
  '';
}
