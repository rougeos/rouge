# Task T074 (the desktop's software on our image): the framework's
# native module, kit_node_host.node (kit/crates/node-host), with the
# renderer built in, as an element. First purpose: measure, inside a
# BuildStream build on a hosted runner, the memory one compile of the
# renderer's main crate takes (about 14 GB on our build machine; a standard
# runner has 16 GB). Not listed by any image yet.
#
# Sources: os/tools/stage-kit-sources, run before bst, stages kit/ and every
# crate of kit's Cargo.lock (`cargo vendor --locked`, which needs the network
# the sandbox lacks) into the gitignored os/build/kit-src/, with the cargo
# configuration that points cargo at the vendored crates; this element takes
# that folder as a plain local source. Cargo.lock's checksums and --locked
# keep the crates pinned, and BuildStream keys the element on the folder's
# content. (A cargo2 source cannot be used: the pinned plugin does not find
# the crates our renderer fork keeps outside its workspace; T221 writes one
# of our own.)
#
# The module links only libc, libm and libgcc_s; Wayland, xkbcommon, EGL,
# Vulkan and fontconfig are loaded at run time, so they are run-time
# dependencies, not build ones. Node is not needed to build it (Node-API
# symbols are resolved when Node loads it).
kind: manual

sources:
- kind: local
  path: build/kit-src
- kind: local
  path: files/kit
  directory: os-files

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# Headers and .pc files some -sys crates look for at build time even when
# they load the library at run time.
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/wayland.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# Loaded at run time by the renderer (dlopen).
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/libglvnd.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/vulkan-icd-loader.bst
- freedesktop-sdk.bst:components/wayland.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst

variables:
  kitdir: '%{prefix}/lib/rouge-kit'
  # The measurement may set it lower to see what fits (T074's plan, way out 1).
  kit-jobs: '%{max-jobs}'

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  - |
    cd kit
    # rust-toolchain.toml names 1.99.1, which rustup would fetch; the
    # element builds with freedesktop-sdk's Rust instead (1.100.0 at our pin).
    rm -f rust-toolchain.toml
    # What freedesktop-sdk and BuildStream set, for comparison with kit.yml's
    # build of the same crates on the same kind of runner.
    {
      echo "rustc: $(rustc --version)"; echo "cargo: $(cargo --version)"
      echo "processors: $(nproc)"; echo "max-jobs: %{max-jobs}"; echo "kit-jobs: %{kit-jobs}"
      env | grep -E '^(CARGO|RUST|MAXJOBS|CFLAGS|CXXFLAGS|LDFLAGS)' | sort
      echo "kit's release profile:"; sed -n '/^\[profile.release/,/^$/p' Cargo.toml
      for f in "${CARGO_HOME:-$HOME/.cargo}"/config* /etc/cargo/config* .cargo/config.toml; do
        [ -f "$f" ] && { echo "== $f"; grep -v '^directory\|^git\|^rev\|^replace-with\|^\[source' "$f"; }
      done
    } | tee ../kit-build-settings.txt
    bash ../os-files/build-measured ../kit-build-memory.txt \
      cargo build --release --frozen --offline -p kit-node-host --jobs "%{kit-jobs}"

  install-commands:
  - install -Dm755 kit/target/release/libkit_node_host.so "%{install-root}%{kitdir}/addon/kit_node_host.node"
  - install -Dm644 kit-build-memory.txt "%{install-root}%{kitdir}/measurements/build-memory.txt"
  - install -Dm644 kit-build-settings.txt "%{install-root}%{kitdir}/measurements/build-settings.txt"
  - install -Dm644 kit/fonts/files/InterVariable.ttf "%{install-root}%{kitdir}/fonts/InterVariable.ttf"
  - install -Dm644 kit/fonts/files/InterVariable-Italic.ttf "%{install-root}%{kitdir}/fonts/InterVariable-Italic.ttf"
  - install -Dm644 kit/fonts/files/FiraCode-VF.ttf "%{install-root}%{kitdir}/fonts/FiraCode-VF.ttf"
  - install -Dm644 LICENSE "%{install-root}%{datadir}/licenses/rouge-kit/LICENSE"
  - install -Dm644 kit/fonts/files/Inter-LICENSE.txt "%{install-root}%{datadir}/licenses/rouge-kit/Inter-LICENSE.txt"
  - install -Dm644 kit/fonts/files/FiraCode-LICENSE.txt "%{install-root}%{datadir}/licenses/rouge-kit/FiraCode-LICENSE.txt"
