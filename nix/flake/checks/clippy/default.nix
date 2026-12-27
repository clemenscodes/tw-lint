{
  craneLibrary,
  source,
  version,
}:
craneLibrary.mkCargoDerivation {
  inherit version;
  pname = "tailwind-linter-clippy";
  src = source;
  cargoArtifacts = null;
  strictDeps = true;
  doInstallCargoArtifacts = false;
  buildPhaseCargoCommand = "cargo clippy --release --locked --workspace --all-features --all-targets -- --deny warnings";
  installPhaseCommand = ''
    touch "$out"
  '';
}
