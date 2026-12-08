{
  description = "ORRERY reproducible Linux development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      devShells = forAllSystems (system:
        let
          pkgs = import nixpkgs { inherit system; };
          runtimeLibraries = with pkgs; [
            libxkbcommon
            libinput
            systemd
            libdrm
            libgbm
            libglvnd
            mesa
            wayland
            wayland-protocols
            seatd
          ];
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [
              nodejs_22
              rustup
              pkg-config
              clang
              cmake
              gnumake
              git
              just
              nix
              strace
              linuxPackages.perf
            ];

            buildInputs = runtimeLibraries;

            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibraries;
            PKG_CONFIG_PATH = pkgs.lib.makeSearchPathOutput "dev" "lib/pkgconfig" runtimeLibraries;

            # Mesa's GBM and DRI modules are separate runtime plugins. On
            # non-NixOS hosts, /run/opengl-driver does not exist, so point
            # Mesa directly at the modules supplied by this flake.
            GBM_BACKENDS_PATH = pkgs.lib.makeSearchPathOutput "lib" "lib/gbm" [ pkgs.mesa ];
            LIBGL_DRIVERS_PATH = pkgs.lib.makeSearchPathOutput "lib" "lib/dri" [ pkgs.mesa ];

            shellHook = ''
              echo "ORRERY development shell"
              echo "Node: $(node --version) (Nixpkgs nodejs_22; CI patch pin: $(cat .node-version))"
              echo "Rust: toolchain selected by rust/rust-toolchain.toml"
              echo "pnpm: run 'corepack prepare pnpm@9.15.9 --activate' once if Corepack has not prepared it"
            '';
          };
        });
    };
}
