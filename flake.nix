{
  inputs = {
    nixpkgs = {
      url = "github:NixOS/nixpkgs/nixos-unstable";
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
    };
    crane = {
      url = "github:ipetkov/crane";
    };
    fenix = {
      url = "github:nix-community/fenix";
      inputs = {
        nixpkgs = {
          follows = "nixpkgs";
        };
      };
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs = {
        nixpkgs = {
          follows = "nixpkgs";
        };
      };
    };
    advisory-db = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
  };

  outputs = {
    self,
    nixpkgs,
    flake-parts,
    crane,
    fenix,
    rust-overlay,
    advisory-db,
    ...
  } @ inputs: let
    system = "x86_64-linux";

    pkgs = import nixpkgs {
      inherit system;
      overlays = [(import rust-overlay)];
    };

    inherit (pkgs) lib;

    rustToolchain = fenix.packages.${system}.fromToolchainFile {
      file = ./rust-toolchain.toml;
      sha256 = "sha256-KUm16pHj+cRedf8vxs/Hd2YWxpOrWZ7UOrwhILdSJBU=";
    };

    craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

    src = lib.fileset.toSource {
      root = ./.;
      fileset = lib.fileset.unions [(craneLib.fileset.commonCargoSources ./.)];
    };

    inherit (craneLib.crateNameFromCargoToml {inherit src;}) pname version;

    args = {
      inherit pname version src cargoArtifacts;
      strictDeps = true;
      doCheck = false;
      buildInputs = with pkgs; [
        libevdev
        udev
      ];
      nativeBuildInputs = with pkgs; [pkg-config];
    };

    cargoArtifacts = craneLib.buildDepsOnly args;

    droidpinch = craneLib.buildPackage (args
      // {
        CARGO_BUILD_RUSTFLAGS = "-C strip=symbols";
      });
  in
    flake-parts.lib.mkFlake {inherit inputs;} {
      imports = [inputs.flake-parts.flakeModules.easyOverlay];
      systems = [system];
      perSystem = {
        config,
        system,
        ...
      }: let
        apps = {inherit droidpinch;};
      in {
        formatter = pkgs.alejandra;

        checks = {
          doc = craneLib.cargoDoc (args // {inherit cargoArtifacts;});

          fmt = craneLib.cargoFmt {inherit src;};

          audit = craneLib.cargoAudit {inherit src advisory-db;};

          clippy = craneLib.cargoClippy (args
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            });

          nextest = craneLib.cargoNextest (args
            // {
              inherit cargoArtifacts;
              partitions = 1;
              partitionType = "count";
            });
        };

        overlayAttrs = apps;

        packages = apps // {default = self.packages.${system}.droidpinch;};

        devShells = {
          default = craneLib.devShell {
            checks = self.checks.${system};
            buildInputs = with pkgs; [
              libevdev
              udev
            ];
            nativeBuildInputs = with pkgs; [
              pkg-config
              rust-analyzer
              cargo-watch
              cargo-audit
              cargo-deny
              cargo-nextest
              libinput
              evtest
            ];
            RUST_SRC_PATH = "${craneLib.rustc}/lib/rustlib/src/rust/library";
            RUST_BACKTRACE = 1;
          };
        };
      };
    };

  nixConfig = {
    extra-substituters = [
      "https://nix-community.cachix.org"
      "https://clemenscodes.cachix.org"
    ];
    extra-trusted-public-keys = [
      "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs="
      "clemenscodes.cachix.org-1:yEwW1YgttL2xdsyfFDz/vv8zZRhRGMeDQsKKmtV1N18="
    ];
  };
}
