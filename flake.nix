{
  description = "A basic flake with a shell";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  inputs.systems.url = "github:nix-systems/default";
  inputs.rust-overlay.url = "github:oxalica/rust-overlay";
  inputs.flake-utils = {
    url = "github:numtide/flake-utils";
    inputs.systems.follows = "systems";
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
      in
      {
        devShells.default =
          with pkgs;
          mkShell {
            packages = [
              aoc-cli
              pkg-config
            ];

            buildInputs = [
              (rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
              z3
            ];

            shellHook = ''
              export CARGO_HOME="$PWD/.cargo"
              export PATH="$HOME/.cargo/bin:$PATH"
            '';
          };
      }
    );
}
