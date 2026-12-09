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
              if [[ "''${GBM_BACKEND:-}" == "nvidia-drm" && -z "''${__EGL_VENDOR_LIBRARY_FILENAMES:-}" ]]; then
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

              # Add the host NVIDIA EGL ICD directory; Nix's library path
              # does not necessarily include the host driver or sibling libs.
              NVIDIA_EGL_LIBRARY=""
              NVIDIA_EGL_LIBRARY_DIR=""
              if [[ -n "''${__EGL_VENDOR_LIBRARY_FILENAMES:-}" && -f "''${__EGL_VENDOR_LIBRARY_FILENAMES}" ]]; then
                NVIDIA_EGL_LIBRARY="$(sed -n 's/.*"library_path"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "''${__EGL_VENDOR_LIBRARY_FILENAMES}" | head -n 1)"
                if [[ -n "$NVIDIA_EGL_LIBRARY" && "$NVIDIA_EGL_LIBRARY" == /* && -f "$NVIDIA_EGL_LIBRARY" ]]; then
                  NVIDIA_EGL_LIBRARY_DIR="$(dirname "$NVIDIA_EGL_LIBRARY")"
                elif [[ -n "$NVIDIA_EGL_LIBRARY" ]]; then
                  for driver_dir in /usr/lib /usr/lib64 /usr/lib/x86_64-linux-gnu /usr/lib/aarch64-linux-gnu /usr/lib/nvidia; do
                    if [[ -f "$driver_dir/$NVIDIA_EGL_LIBRARY" ]]; then
                      NVIDIA_EGL_LIBRARY="$driver_dir/$NVIDIA_EGL_LIBRARY"
                      NVIDIA_EGL_LIBRARY_DIR="$driver_dir"
                      break
                    fi
                  done
                fi
                if [[ -n "$NVIDIA_EGL_LIBRARY_DIR" && -d "$NVIDIA_EGL_LIBRARY_DIR" ]]; then
                  # NEVER add the host's complete /usr/lib directory to
                  # LD_LIBRARY_PATH inside a Nix shell. That exposes host
                  # libc.so.6 and can break Nix executables with GLIBC_PRIVATE
                  # symbol mismatches. Expose only NVIDIA driver objects in a
                  # private, filtered directory; generic dependencies remain
                  # resolved from the Nix runtime path.
                  NVIDIA_EGL_RUNTIME_DIR="''${XDG_CACHE_HOME:-$HOME/.cache}/orrery/nvidia-egl-libs"
                  export ORRERY_NVIDIA_EGL_RUNTIME_DIR="$NVIDIA_EGL_RUNTIME_DIR"
                  mkdir -p "$NVIDIA_EGL_RUNTIME_DIR"
                  for nvidia_lib in "$NVIDIA_EGL_LIBRARY_DIR"/libnvidia-*.so* "$NVIDIA_EGL_LIBRARY_DIR"/libEGL_nvidia.so* "$NVIDIA_EGL_LIBRARY_DIR"/libGLX_nvidia.so*; do
                    [[ -e "$nvidia_lib" ]] || continue
                    ln -sf "$nvidia_lib" "$NVIDIA_EGL_RUNTIME_DIR/$(basename "$nvidia_lib")"
                  done
                  case ":$LD_LIBRARY_PATH:" in
                    *":$NVIDIA_EGL_RUNTIME_DIR:"*) ;;
                    *) export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:$NVIDIA_EGL_RUNTIME_DIR" ;;
                  esac
                fi
              fi

              echo "ORRERY development shell"
              echo "GBM backend path: ''${GBM_BACKENDS_PATH:-<host backend not found>}"
              echo "GBM backend selector: ''${GBM_BACKEND:-<default>}"
              echo "EGL vendor manifest: ''${__EGL_VENDOR_LIBRARY_FILENAMES:-<host manifest not found>}"
              echo "NVIDIA EGL vendor library: ''${NVIDIA_EGL_LIBRARY:-<not resolved>}"
              echo "NVIDIA EGL library directory: ''${NVIDIA_EGL_LIBRARY_DIR:-<not resolved>}"
              echo "NVIDIA EGL filtered runtime directory: ''${NVIDIA_EGL_RUNTIME_DIR:-<not created>}"
              echo "Node: $(node --version) (Nixpkgs nodejs_22; CI patch pin: $(cat .node-version))"
              echo "Rust: toolchain selected by rust/rust-toolchain.toml"
              echo "pnpm: run 'corepack prepare pnpm@9.15.9 --activate' once if Corepack has not prepared it"
            '';
          };
        });
    };
}
