{
  description = "ORRERY reproducible Linux development tools; native host graphics runtime";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      devShells = forAllSystems (system:
        let
          pkgs = import nixpkgs { inherit system; };
        in {
          default = pkgs.mkShell {
            # Nix is a toolchain/developer-environment optimisation only.
            # ORRERY runs on CachyOS and must link/load its graphics stack
            # from the host: NVIDIA driver, GLVND, EGL, GBM, DRM and Wayland.
            # Do not add Nix graphics libraries to buildInputs, export a
            # Nix LD_LIBRARY_PATH, or override host EGL/GBM vendor discovery.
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

            shellHook = ''
              # Nix supplies pkg-config itself, but native compositor .pc files
              # (libseat, libdrm, libinput, GBM, etc.) belong to CachyOS.
              # Search host development metadata first, then retain Nix metadata
              # for tool-only dependencies.
              export PKG_CONFIG_PATH="/usr/lib/pkgconfig:/usr/lib64/pkgconfig:/usr/lib/x86_64-linux-gnu/pkgconfig:/usr/share/pkgconfig:/usr/local/lib/pkgconfig:/usr/local/share/pkgconfig''${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"

              if ! pkg-config --exists libseat; then
                echo "ERROR: host libseat.pc was not found. Install CachyOS's libseat development package." >&2
                echo "PKG_CONFIG_PATH=$PKG_CONFIG_PATH" >&2
                exit 1
              fi

              echo "ORRERY development shell (Nix tools; host graphics/runtime dependencies)"
              echo "Host graphics: CachyOS/NVIDIA driver + host GLVND/EGL/GBM"
              echo "Nix does not override LD_LIBRARY_PATH, EGL vendor manifests, or GBM plugin discovery."
              echo "Host libseat: $(pkg-config --modversion libseat)"
              echo "Node: $(node --version) (Nixpkgs nodejs_22; CI patch pin: $(cat .node-version))"
              echo "Rust: toolchain selected by rust/rust-toolchain.toml"
              echo "pnpm: run 'corepack prepare pnpm@9.15.9 --activate' once if Corepack has not prepared it"
            '';
          };
        });
    };
}
