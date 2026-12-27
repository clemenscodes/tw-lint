{ inputs, ... }:
{
  systems = [
    "aarch64-darwin"
    "aarch64-linux"
    "x86_64-darwin"
    "x86_64-linux"
  ];

  perSystem =
    { system, ... }:
    let
      pkgs = import inputs.nixpkgs {
        inherit system;
        overlays = [
          inputs.rust-overlay.overlays.default
          (import ./overlays)
        ];
      };

      inherit (inputs) self;

      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ../../rust-toolchain.toml;

      craneLibrary = (inputs.crane.mkLib pkgs).overrideToolchain rustToolchain;

      crateSource = import ../lib/crate_source {
        inherit (pkgs) lib;
        inherit self;
      };

      cratePaths = import ../lib/crate_paths {
        inherit (pkgs) lib;
        inherit self;
      };

      crateDefinition =
        directory:
        let
          crate = import ../../${directory}/nix // {
            inherit directory;
          };
        in
        crate // { paths = cratePaths crate; };

      crates = map crateDefinition (
        pkgs.lib.filter (pkgs.lib.hasPrefix "crates/") (pkgs.lib.importTOML ../../Cargo.toml)
        .workspace.members
      );

      programCrate = crateDefinition "crates/tailwind_linter/presentation/command_line";

      inherit ((pkgs.lib.importTOML ../../Cargo.toml).workspace.package) version;

      formatter = pkgs.nixfmt-tree;

      packages = {
        gates = pkgs.callPackage ./packages/gates {
          inherit craneLibrary;
          lockFile = ../../Cargo.lock;
        };
        tw-lint = pkgs.callPackage ./packages/tw_lint {
          inherit craneLibrary;
          inherit (programCrate) name;
          source = crateSource programCrate;
        };
        default = packages.tw-lint;
      };

      devShells = {
        default = pkgs.callPackage ./devShells/tailwind_linter {
          inherit formatter rustToolchain;
          inherit (packages) gates;
        };
      };

      checks = pkgs.callPackages ./checks {
        inherit
          craneLibrary
          crateSource
          crates
          self
          version
          ;
        inherit (packages) gates;
        outputNames =
          map (name: "${name} package") (pkgs.lib.attrNames packages)
          ++ map (name: "${name} shell") (pkgs.lib.attrNames devShells)
          ++ [ "formatter formatter" ];
      };
    in
    {
      _module.args = { inherit pkgs; };

      inherit
        formatter
        packages
        devShells
        checks
        ;
    };
}
