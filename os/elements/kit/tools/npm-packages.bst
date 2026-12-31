# Build tools, never in an image (task T257, stage 2): the npm packages the
# style compiler and the bundle step load in the build sandbox, each taken
# as a tarball (a remote source) from npm's registry at the version the repository's yarn.lock
# names (D179: JavaScript text only). React, react-reconciler and scheduler
# end up inside every app's bundle; tailwindcss, magic-string and its
# sourcemap-codec are the style compiler's; esbuild's is only its
# JavaScript wrapper (lib/main.js), pointed at kit/tools/esbuild.bst's
# binary through ESBUILD_BINARY_PATH: its per-platform packages, which hold
# the prebuilt binaries, are not taken, and its install script never runs.
#
# Yarn's lock keeps a checksum of its own archive of a package, not of the
# registry's tarball: a new version's tarball is checked against the sha512
# that the registry names for it, and pinned by its sha256 below. The build
# fails when any of them holds a file named *.node or *.wasm, or an ELF, Mach-O
# or WebAssembly object (os/files/kit-tools/npm-text-only, with a self-test
# that runs first).
kind: manual

sources:
- kind: remote
  url: npm:react/-/react-19.3.1.tgz
  filename: react.tgz
  directory: tarballs
  ref: 56936913918dcf1f7a6fe58784e79df54b18200a88655ce809cf5e9c4ef871aa
- kind: remote
  url: npm:react-reconciler/-/react-reconciler-0.34.0.tgz
  filename: react-reconciler.tgz
  directory: tarballs
  ref: 71f0abf2a7a9a1da56e024027dd4e5e014e8f67050538a2ca953f3bfa34a0a8f
- kind: remote
  url: npm:scheduler/-/scheduler-0.28.0.tgz
  filename: scheduler.tgz
  directory: tarballs
  ref: 302995d590e3c0a11eeb40d1d0f299c1df1800135d599d85cdd5faeb614f32d6
- kind: remote
  url: npm:tailwindcss/-/tailwindcss-4.3.5.tgz
  filename: tailwindcss.tgz
  directory: tarballs
  ref: 3e30a765102ecded1dc1bf50d95de93d94ae0807f86cda155bb2aff4945ebb8b
- kind: remote
  url: npm:magic-string/-/magic-string-1.5.3.tgz
  filename: magic-string.tgz
  directory: tarballs
  ref: bbd2916fa62bcec6958021f025dc3de46d0a43689690fe450445c0e0edc41492
- kind: remote
  url: npm:@jridgewell/sourcemap-codec/-/sourcemap-codec-1.6.0.tgz
  filename: '@jridgewell__sourcemap-codec.tgz'
  directory: tarballs
  ref: f30a35f6af8c347d01b8ff2f8662272f7d986cf21b916704d86c249a90b97e25
- kind: remote
  url: npm:esbuild/-/esbuild-0.28.2.tgz
  filename: esbuild.tgz
  directory: tarballs
  ref: e045f94c235c7adc50e77ba2a579c7bec41b496b6b47c3a7845f7c1e19959a88
- kind: local
  path: files/kit-tools
  directory: kit-tools

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/tar.bst
- freedesktop-sdk.bst:components/gzip.bst

variables:
  kitbuilddir: '%{libdir}/rouge-kit-build'
  licensedir: '%{datadir}/licenses/rouge-kit-build/npm'

config:
  build-commands:
  # Each tarball unpacked as npm would (its one top folder, "package",
  # dropped), into node_modules under the package's name.
  - |
    set -eu
    for t in tarballs/*.tgz; do
      n=${t#tarballs/}; n=${n%.tgz}; n=${n/__//}
      mkdir -p "node_modules/$n"
      tar -xzf "$t" -C "node_modules/$n" --strip-components=1
    done
  - bash kit-tools/npm-text-only --self-test
  - bash kit-tools/npm-text-only node_modules

  install-commands:
  - |
    set -eu
    for p in node_modules/* node_modules/@jridgewell/*; do
      case "$p" in node_modules/@jridgewell) continue ;; esac
      n=${p#node_modules/}
      mkdir -p "%{install-root}%{kitbuilddir}/node_modules/$n"
      cp -R "$p"/. "%{install-root}%{kitbuilddir}/node_modules/$n/"
      lic=""
      for f in "$p"/LICENSE* "$p"/LICENCE* "$p"/license*; do [ -f "$f" ] && lic="$f"; done
      [ -n "$lic" ] || { echo "licences: npm package $n has no licence file"; exit 1; }
      install -Dm644 "$lic" "%{install-root}%{licensedir}/$n/${lic##*/}"
    done
