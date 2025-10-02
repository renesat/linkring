{inputs, ...}: {
  perSystem = {pkgs, ...}: let
    craneLib = inputs.crane.mkLib pkgs;
    src = craneLib.cleanCargoSource ../.;

    commonArgs = {
      pname = "ding";
      version = "0.0.1";

      inherit src;
      strictDeps = true;

      nativeBuildInputs = [
        pkgs.pkg-config
      ];
      buildInputs = [
        pkgs.openssl
      ];
    };
    cargoArtifacts = craneLib.buildDepsOnly commonArgs;
    individualCrateArgs =
      commonArgs
      // {
        inherit cargoArtifacts;

        doCheck = false;
      };

    linkring-cli = craneLib.buildPackage (
      individualCrateArgs
      // {
        inherit (craneLib.crateNameFromCargoToml {cargoToml = ../linkring-cli/Cargo.toml;}) version pname;
        cargoExtraArgs = "-p linkring-cli";
      }
    );

    linkring = craneLib.buildPackage (
      individualCrateArgs
      // {
        inherit (craneLib.crateNameFromCargoToml {cargoToml = ../linkring-cli/Cargo.toml;}) version pname;
        cargoExtraArgs = "-p linkring";
      }
    );
  in {
    packages = {
      inherit linkring-cli linkring;
    };
    # packages.defult = craneLib.buildPackage {
    #   src = ./.;
    # };
  };
}
