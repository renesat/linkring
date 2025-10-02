{
  inputs,
  config,
  ...
}: let
  inherit (config.flake) toolchain;
in {
  imports = [
    inputs.git-hooks.flakeModule
    inputs.devshell.flakeModule
    inputs.treefmt-nix.flakeModule
  ];

  perSystem = {
    config,
    lib,
    pkgs,
    system,
    ...
  }: {
    treefmt.programs = {
      alejandra.enable = true;
      rustfmt.enable = true;
    };

    pre-commit.settings = {
      hooks = {
        treefmt = {
          enable = true;
          package = config.treefmt.build.wrapper;
        };
        deadnix = {
          enable = true;
          args = ["--edit"];
        };
        statix = {
          enable = true;
          settings = {
            format = "stderr";
          };
        };
        ripsecrets.enable = true;
        nil.enable = true;
        clippy = {
          enable = true;
          packageOverrides.cargo = toolchain.${system};
          packageOverrides.clippy = toolchain.${system};
          extraPackages = [pkgs.openssl pkgs.pkg-config];
        };
        cargo-machete = {
          enable = true;
          name = "cargo-machete";
          description = "Remove unused Rust dependencies with this one weird trick!";
          language = "rust";
          pass_filenames = false;
          entry = lib.getExe pkgs.cargo-machete;
          args = [
            "linkring"
            "linkring-cli"
          ];
        };
        zizmor.enable = true;
      };
      settings = {
        rust = {
          check.cargoDeps = pkgs.rustPlatform.importCargoLock {
            lockFile = ../../Cargo.lock;
          };
        };
      };
    };
  };
}
