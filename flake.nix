{
  description = "A Nix(OS) Flake for todo-tree!";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = {
    self,
    nixpkgs,
  }: let
    forAllSystems = f:
      nixpkgs.lib.genAttrs ["x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin"]
      (system: f nixpkgs.legacyPackages.${system});
  in {
    packages = forAllSystems (pkgs: rec {
      todo-tree = pkgs.rustPlatform.buildRustPackage {
        pname = "todo-tree";
        version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
        src = self;
        cargoLock.lockFile = ./Cargo.lock;
        doCheck = false;
        meta.mainProgram = "todo-tree";
      };
      default = todo-tree;
    });

    devShells = forAllSystems (pkgs: {
      default = pkgs.mkShell {
        inputsFrom = [self.packages.${pkgs.stdenv.hostPlatform.system}.todo-tree];
        env.RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        packages = with pkgs; [
          clippy
          rustfmt
          rust-analyzer
          cargo-nextest
        ];
      };
    });
  };
}
