{
  craneLibrary,
  source,
  version,
}:
craneLibrary.cargoDeny {
  inherit version;
  pname = "tailwind-linter";
  src = source;
  cargoDenyChecks = "licenses";
}
