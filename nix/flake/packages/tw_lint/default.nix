{
  craneLibrary,
  lib,
  makeWrapper,
  name,
  source,
  tailwindcss-language-server,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
in
craneLibrary.buildPackage {
  inherit (workspace) version;
  pname = "tw-lint";
  src = source;
  strictDeps = true;
  doCheck = false;
  cargoExtraArgs = "--package ${name}";
  nativeBuildInputs = [ makeWrapper ];
  postInstall = ''
    wrapProgram "$out/bin/tw-lint" \
      --prefix PATH : "${lib.makeBinPath [ tailwindcss-language-server ]}"
  '';
  meta.mainProgram = "tw-lint";
}
