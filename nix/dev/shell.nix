{config, ...}: let
  inherit (config.flake) toolchain;
in {
  perSystem = {
    pkgs,
    config,
    system,
    lib,
    ...
  }: {
    devshells.default = {
      packages =
        [
          toolchain.${system}
          pkgs.openssl
        ]
        ++ lib.optionals pkgs.stdenv.isDarwin (
          with pkgs.darwin.apple_sdk.frameworks; [
            IOKit
          ]
        );

      commands = [
        {
          package = pkgs.just;
          help = "Commands runner";
        }
        {
          package = pkgs.bacon;
          help = "Background code checker";
        }
        {
          package = config.treefmt.build.wrapper;
          help = "Code formatter";
        }
        {
          package = pkgs.nix-tree;
          help = "Interactively browse dependency graphs of Nix derivations";
        }
        {
          package = pkgs.nvd;
          help = "Diff two nix toplevels and show which packages were upgraded";
        }
        {
          package = pkgs.nix-diff;
          help = "Explain why two Nix derivations differ";
        }
        {
          package = pkgs.nix-output-monitor;
          help = "Nix Output Monitor (a drop-in alternative for `nix` which shows a build graph)";
        }
        {
          package = pkgs.nix-update;
          help = "Nix utils for update packages";
        }
        {
          package = pkgs.just;
          help = "Commands runner";
        }
      ];

      devshell.startup.pre-commit.text = config.pre-commit.installationScript;

      env = [
        {
          name = "OPENSSL_NO_VENDOR";
          value = 1;
        }
        {
          name = "OPENSSL_LIB_DIR";
          value = "${lib.getLib pkgs.openssl}/lib";
        }
        {
          name = "OPENSSL_DIR";
          value = "${lib.getDev pkgs.openssl}";
        }
        {
          name = "LD_LIBRARY_PATH";
          value = lib.makeLibraryPath [pkgs.openssl];
        }
      ];
    };
  };
}
