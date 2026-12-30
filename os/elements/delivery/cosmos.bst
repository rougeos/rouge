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
# BEFORE THIS LANDS: the pin is a commit on a work branch, at which the app
# asks for a window and the graphics card only. The network and sound that the
# app declares come in one commit with the pin of every kit element, and their
# lines in the rights list with it.
#
# NOTHING SHUTS A PAGE IN YET: delivery/web-engine.bst. Until the protection of
# pages is in (T2732), this Cosmos is for test images and local pages only.
# License texts: none. `kit-react package` writes them into the package's own
# files: the app's and those of the code in its bundle.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: a0433f653ba89d142fcf81fdefd49ca4e55043ef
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
# The catalogue's icons (os/tools/app-catalogue).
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
