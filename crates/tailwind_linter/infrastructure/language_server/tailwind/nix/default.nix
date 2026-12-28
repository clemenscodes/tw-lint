{
  name = "tailwind_linter_infrastructure_language_server_tailwind";
  testPaths = [ "crates/tailwind_linter/infrastructure/language_server/tailwind/tests" ];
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
