{
  name = "tailwind_linter_infrastructure_setting_source_toml";
  check =
    { gates }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${gates}/bin/gates test";
      };
    };
}
