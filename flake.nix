{
  description = "Simple Freenet guestbook website";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    freenet.url = "github:freenet/freenet-core/v1.0.1";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      freenet,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
          targets = [ "wasm32-unknown-unknown" ];
        };

        freenet-bin = freenet.packages.${system}.freenet;

        fdev = freenet-bin.overrideAttrs (old: {
          pname = "fdev";
          cargoBuildFlags = [
            "--package=fdev"
            "--bin=fdev"
          ];
          meta = old.meta // {
            description = "Freenet development tool";
            mainProgram = "fdev";
          };
        });
      in
      {
        packages.fdev = fdev;

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            freenet-bin
            fdev

            rustToolchain
            cargo-make

            bun

            vue-language-server
            vscode-langservers-extracted
            vtsls

            jq
          ];

        };
      }
    );
}
