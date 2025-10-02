{
  inputs,
  lib,
  config,
  ...
}: {
  flake.toolchain = lib.mergeAttrsList (lib.map (system: {
      ${system} = inputs.fenix.packages.${system}.stable.withComponents [
        "cargo"
        "clippy"
        "rust-src"
        "rustc"
        "rustfmt"
        "rust-analyzer"
      ];
    })
    config.systems);
}
