{
  name = "tailwind_linter_presentation_command_line";
  testPaths = [ "crates/tailwind_linter/presentation/command_line/tests" ];
  check =
    {
      lib,
      tailwindcss-language-server,
      gates,
    }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${gates}/bin/gates test";
        TW_LINT_SERVER = lib.getExe tailwindcss-language-server;
      };
    };
}
