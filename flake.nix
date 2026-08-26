{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
  };

  outputs = { nixpkgs, ... }: let
    forAllSystems = function:
      nixpkgs.lib.genAttrs [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-darwin"
        "x86_64-linux"
      ] (system: function nixpkgs.legacyPackages.${system});
  in {
    devShell = forAllSystems (pkgs: pkgs.mkShell {
      buildInputs = with pkgs; [
        cargo
        clippy
        cargo-expand
        rustfmt
      ];
    });
  };
}
