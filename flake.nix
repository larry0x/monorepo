{
  description = "Public projects, and the configuration files and justfile recipes shared by all repositories";

  # The functions in lib take each repository's own `pkgs`, so a repository that
  # sets `inputs.tools.inputs.nixpkgs.follows = "nixpkgs"` pins one nixpkgs, and
  # its own flake.lock decides every tool version.
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      # nixpkgs is the single source of truth for the Rust toolchain: the
      # devShell and CI both take it from here. CI runs on x86_64-linux;
      # development happens on an Apple Silicon Mac.
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
      ];

      forEachSystem = f: nixpkgs.lib.genAttrs systems f;
    in
    {
      # The functions other repositories call to take files from this one. The
      # shared files are the ones at the root, which this repository uses too.
      lib = import ./projects/tools/lib.nix {
        root = self.outPath;
        rev = self.rev or null;
      };

      # A library has no package of its own: an app builds it from source as
      # a cargo dependency.

      # The development shell: every tool the just recipes wrap.
      devShells = forEachSystem (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = self.lib.packages pkgs ++ [
              # biome.json and tsconfig.json are JSON, which Biome checks.
              pkgs.biome

              # Portable JavaScript runtime for running browser-logic unit tests in CI.
              pkgs.quickjs

              # The Rust toolchain: four packages built from one rustc
              # release, so their versions cannot skew; bump with
              # `just bump-tools`. cargo does not pull in the compiler by
              # itself, so rustc must be listed where this is built.
              pkgs.cargo
              pkgs.clippy
              pkgs.rustc
              pkgs.rustfmt
            ];
          };
        }
      );
    };
}
