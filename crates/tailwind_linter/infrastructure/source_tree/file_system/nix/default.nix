{
  name = "tailwind_linter_infrastructure_source_tree_file_system";
  check =
    { test-processes }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${test-processes}/bin/test-processes";
      };
    };
}
