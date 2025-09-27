{inputs, ...}: {
  imports = [
    inputs.git-hooks.flakeModule
    inputs.devshell.flakeModule
    inputs.treefmt-nix.flakeModule
  ];

  perSystem = {config, ...}: {
    treefmt.programs = {
      alejandra.enable = true;
      rustfmt.enable = true;
    };

    pre-commit.settings.hooks = {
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
    };
  };
}
