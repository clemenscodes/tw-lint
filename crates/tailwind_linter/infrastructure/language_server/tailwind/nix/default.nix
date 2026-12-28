{
  name = "tailwind_linter_infrastructure_language_server_tailwind";
  testPaths = [ "crates/tailwind_linter/infrastructure/language_server/tailwind/tests" ];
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
