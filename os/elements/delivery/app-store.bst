# Software (com.rougeos.Store, apps/app-store; task T2397), the app in which a
# person looks for apps, as a Flatpak on the framework's extension. It is in
# the TEST/dev image's own app installation (delivery/repo.bst, then
# delivery/core.bst), and in no product image.
#
# Built as delivery/test-app.bst is, offline, from our repository at the commit
# kit/node-host.bst is pinned to: the refs are moved together. The framework's
# command (`kit-react package`) writes the whole package from the app's own
# declaration; nothing is added or edited here. Its one request beyond a window
# and the graphics card is the apps service's socket (kit.usesAppsService),
# which the image grants to this id alone (rouge/flatpak-config.bst, T516). Its
# helper is the catalog reader (delivery/app-store-catalog-reader.bst).
#
# The steps every such app has are in files/delivery/package-app, so that the
# element of another app is this one with its folder, id and options.
# License texts: none. `kit-react package` writes them into the package's own
# files: the app's, those of the code in its bundle, and the helper's.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 77bfc5ef5915732673691391be4457ffd6e7fae5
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
- filename: delivery/app-store-catalog-reader.bst
  config:
    location: /delivery/catalog-reader
# The extension the app declares, by the name and branch it was made with.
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
    bash os-delivery/package-app apps/app-store com.rougeos.Store %{arch} \
      --helper /delivery/catalog-reader/catalog-reader \
      --helper-licenses /delivery/catalog-reader/licenses

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
