{
  name = "tailwind_linter_presentation_command_line";
  testPaths = [ "crates/tailwind_linter/presentation/command_line/tests" ];
  check =
    {
      lib,
      tailwindcss-language-server,
    }:
    {
      inputs = [ ];
      environment = {
        TW_LINT_SERVER = lib.getExe tailwindcss-language-server;
      };
    };
}
