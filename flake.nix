{
  description = "narbuto development environment and build outputs";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, flake-utils, fenix, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ fenix.overlays.default ];
        };

        rustToolchain = fenix.packages.${system}.stable.withComponents [
          "cargo"
          "clippy"
          "rust-src"
          "rustc"
          "rustfmt"
          "rust-analyzer"
          "llvm-tools-preview"
        ];

        rustBuildToolchain = fenix.packages.${system}.stable.withComponents [
          "cargo"
          "rustc"
        ];

        rustPlatform = pkgs.makeRustPlatform {
          cargo = rustBuildToolchain;
          rustc = rustBuildToolchain;
        };

        cleanAppSource = pkgs.lib.cleanSourceWith {
          src = ./app;
          filter = path: type:
            let baseName = builtins.baseNameOf path;
            in !(baseName == "target" || baseName == "result");
        };

        narbuto = rustPlatform.buildRustPackage {
          pname = "narbuto";
          version = "0.4.0";
          src = cleanAppSource;
          cargoLock.lockFile = ./app/Cargo.lock;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ openssl ];

          meta = with pkgs.lib; {
            description = "Personal website application for narbuto";
            license = licenses.asl20;
            mainProgram = "narbuto";
            platforms = platforms.linux ++ platforms.darwin;
          };
        };

        image = pkgs.dockerTools.buildLayeredImage {
          name = "narbuto";
          tag = narbuto.version;
          contents = [ pkgs.cacert narbuto ];
          config = {
            Cmd = [ "${narbuto}/bin/narbuto" ];
            Env = [
              "RUST_LOG=info"
              "NARBUTO_HOST=0.0.0.0"
              "NARBUTO_PORT=8080"
              "NARBUTO_CONTENT_REPOSITORY=simisimis/project-blog"
              "NARBUTO_CONTENT_BRANCH=main"
              "NARBUTO_CONTENT_PATH=projects"
              "NARBUTO_CONTENT_RAW_BASE_URL=https://raw.githubusercontent.com"
              "NARBUTO_REFRESH_INTERVAL_SECONDS=300"
              "NARBUTO_REFRESH_TIMEOUT_SECONDS=10"
              "NARBUTO_REFRESH_RETRY_LIMIT=3"
            ];
            ExposedPorts = { "8080/tcp" = { }; };
            WorkingDir = "/app";
          };
        };
      in {
        packages = {
          default = narbuto;
          narbuto = narbuto;
          image = image;
        };

        apps.default = flake-utils.lib.mkApp { drv = narbuto; };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            rustToolchain
            just
            jq
            git
            jujutsu
            pkg-config
            openssl
          ];

          shellHook = ''
            echo "Entered narbuto dev shell (Rust + tooling)."
            user_shell=$(getent passwd "$(whoami)" |cut -d: -f 7)
            exec "$user_shell"
          '';
        };
      });
}
