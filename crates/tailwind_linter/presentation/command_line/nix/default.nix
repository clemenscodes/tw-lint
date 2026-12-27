{
  name = "tailwind_linter_presentation_command_line";
  testPaths = [ "crates/tailwind_linter/presentation/command_line/tests" ];
  check =
    {
      lib,
      tailwindcss-language-server,
      test-processes,
    }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${test-processes}/bin/test-processes";
        TW_LINT_SERVER = lib.getExe tailwindcss-language-server;
      };
    };
}
