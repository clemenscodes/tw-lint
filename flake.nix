{
  description = "tw-lint — Tailwind LSP-driven linter/fixer";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";
  };
  outputs = { self, nixpkgs, flake-utils, crane }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        server = pkgs.tailwindcss-language-server;

        craneLib = crane.mkLib pkgs;

        # commonCargoSources drops every non-Rust file, which would take
        # rustfmt.toml, clippy.toml and deny.toml with it. The first two would
        # leave the fmt and clippy gates judging this tree by defaults instead
        # of by its own settings. The third is worse, because cargo deny falls
        # back to its own policy without saying so and the license gate then
        # passes for a reason that has nothing to do with the list it was meant
        # to enforce. The fixtures are unioned in because the tests read them.
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            (craneLib.fileset.commonCargoSources ./.)
            ./rustfmt.toml
            ./clippy.toml
            ./deny.toml
            ./tests/fixtures
          ];
        };

        commonArgs = {
          inherit src;
          pname = "tw-lint";
          version = "0.1.0";
          strictDeps = true;
        };

        # Cache cargo dependencies separately so a code-only change doesn't
        # rebuild the world.
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;

        unwrapped = craneLib.buildPackage (commonArgs // {
          inherit cargoArtifacts;
          # Tests are their own gate below, so the package build does not run
          # them a second time.
          doCheck = false;
        });

        # The binary shells out to the Tailwind language server, so it has to
        # find one. Wrapping is what makes this runnable anywhere rather than
        # only on a machine that happens to have the server installed already.
        wrapped = pkgs.runCommand "tw-lint"
          { nativeBuildInputs = [ pkgs.makeWrapper ]; } ''
          mkdir -p $out/bin
          makeWrapper ${unwrapped}/bin/tw-lint $out/bin/tw-lint \
            --prefix PATH : ${pkgs.lib.makeBinPath [ server ]}
        '';

        cargoFmt = craneLib.cargoFmt { inherit src; };

        cargoClippy = craneLib.cargoClippy (commonArgs // {
          inherit cargoArtifacts;
          cargoClippyExtraArgs = "--all-targets -- -D warnings";
        });

        # Only the unit tests. The end to end tests start a real language
        # server and talk to it, which a build sandbox has neither the network
        # nor the server for, so running them here would fail for a reason that
        # has nothing to do with the code.
        cargoTest = craneLib.cargoTest (commonArgs // {
          inherit cargoArtifacts;
          cargoTestExtraArgs = "--lib";
        });

        # This crate ends up in the dependency tree of a product that is sold,
        # so the license of everything it drags along is a build failure rather
        # than something to notice later. deny.toml holds the list.
        cargoDeny = craneLib.cargoDeny {
          inherit src;
          cargoDenyChecks = "licenses";
        };
      in {
        packages.default = wrapped;
        packages.tw-lint = wrapped;

        apps.default = {
          type = "app";
          program = "${wrapped}/bin/tw-lint";
        };

        checks = {
          inherit cargoFmt cargoClippy cargoTest cargoDeny;
          tw-lint = unwrapped;
        };

        devShells.default = pkgs.mkShell {
          packages = [
            pkgs.cargo
            pkgs.rustc
            pkgs.clippy
            pkgs.rustfmt
            pkgs.cargo-deny
            pkgs.nodejs
            server
          ];
        };
      });
}
