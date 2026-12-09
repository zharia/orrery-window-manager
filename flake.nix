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

            # Do not force Mesa's GBM/DRI plugin directories here. The
            # compositor must use the host's active GPU vendor stack (e.g.
            # NVIDIA EGL/GBM), and its startup gate rejects software GL.
            # Driver plugin discovery is deliberately left to the host.
            shellHook = ''
              # Nix's libgbm defaults to the NixOS-only /run/opengl-driver
              # path. Discover the host GPU plugin on non-NixOS systems.
              if [[ -z "''${GBM_BACKENDS_PATH:-}" ]]; then
                for gbm_dir in /usr/lib/gbm /usr/lib64/gbm /usr/lib/x86_64-linux-gnu/gbm /usr/lib/aarch64-linux-gnu/gbm /run/opengl-driver/lib/gbm; do
                  if [[ -f "$gbm_dir/nvidia-drm_gbm.so" ]]; then
                    export GBM_BACKENDS_PATH="$gbm_dir"
                    export GBM_BACKEND=nvidia-drm
                    break
                  elif [[ -f "$gbm_dir/dri_gbm.so" ]]; then
                    export GBM_BACKENDS_PATH="$gbm_dir"
                    export GBM_BACKEND=dri
                    break
                  fi
                done
              fi

              # Nix's libEGL/GLVND does not necessarily search the host
              # vendor-manifest directory on non-NixOS. GBM can succeed while
              # EGL fails to resolve the host NVIDIA implementation.
              if [[ "''${GBM_BACKEND:-}''" == "nvidia-drm" && -z "''${__EGL_VENDOR_LIBRARY_FILENAMES:-}''" ]]; then
                for vendor_dir in /usr/share/glvnd/egl_vendor.d /etc/glvnd/egl_vendor.d; do
                  for vendor_json in "$vendor_dir"/*.json; do
                    [[ -f "$vendor_json" ]] || continue
                    if grep -qi nvidia "$vendor_json"; then
                      export __EGL_VENDOR_LIBRARY_FILENAMES="$vendor_json"
                      break 2
                    fi
                  done
                done
              fi

              echo "ORRERY development shell"
              echo "GBM backend path: ''${GBM_BACKENDS_PATH:-<host backend not found>}"
              echo "GBM backend selector: ''${GBM_BACKEND:-<default>}"
              echo "EGL vendor manifest: ''${__EGL_VENDOR_LIBRARY_FILENAMES:-<host manifest not found>}"
              echo "Node: $(node --version) (Nixpkgs nodejs_22; CI patch pin: $(cat .node-version))"
              echo "Rust: toolchain selected by rust/rust-toolchain.toml"
              echo "pnpm: run 'corepack prepare pnpm@9.15.9 --activate' once if Corepack has not prepared it"
            '';
          };
        });
    };
}
