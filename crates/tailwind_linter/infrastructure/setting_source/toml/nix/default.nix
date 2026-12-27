{
  name = "tailwind_linter_infrastructure_setting_source_toml";
  check =
    { test-processes }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${test-processes}/bin/test-processes";
      };
    };
}
