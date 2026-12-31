# Cosmos (com.rougeos.Cosmos, apps/cosmos; task T2731), our browser, as a
# Flatpak on the framework's extension and the web engine's
# (delivery/web-engine.bst). It is in the TEST/dev image's own app installation
# (delivery/core.bst), beside Software, and in no product image. It is not in
# delivery/repo.bst, which makes what would be published: that may not hold the
# engine, and an app is not published without the extensions it names.
#
# Built as delivery/app-store.bst is, by the same steps
# (files/delivery/package-app), from our repository at the commit
# kit/node-host.bst is pinned to: the refs are moved together. The framework's
# command (`kit-react package`) writes the whole package from the app's own
# declaration; nothing is added or edited here. What it asks for is checked
# against files/delivery/core/rights/com.rougeos.Cosmos.
#
# Its pages are shut in by the engine's own protection through a helper
# (delivery/web-engine.bst, T2783). The engine is not our build yet: this Cosmos
# is for test images only (D570).
# License texts: none. `kit-react package` writes them into the package's own
# files: the app's and those of the code in its bundle.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: c7b8a5e27302282206c1a4ee814bbc354c0f55c0
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: tools/app-catalogue
  directory: os-catalogue
- kind: local
  path: files/delivery
  directory: os-delivery

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
# The catalogue's entry and icons (os/tools/app-catalogue).
- freedesktop-sdk.bst:components/librsvg.bst
- freedesktop-sdk.bst:components/python3.bst
# For its source-commit: the bundle and the module must come from one commit.
- kit/node-host.bst
- kit/tools/esbuild.bst
- kit/tools/oxc-parser.bst
- kit/tools/npm-packages.bst
# The extension the app declares, by the name and branch it was made with; its
# framework.json names the engine's too.
- filename: delivery/framework.bst
  config:
    location: /delivery/framework

variables:
  strip-binaries: ''
  kitdir: '%{prefix}/lib/rouge/kit'
  kitbuild: '%{libdir}/rouge-kit-build'

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'
  KITDIR: '%{kitdir}'
  KITBUILD: '%{kitbuild}'

config:
  build-commands:
  - |
    bash os-delivery/package-app apps/cosmos com.rougeos.Cosmos %{arch}

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
