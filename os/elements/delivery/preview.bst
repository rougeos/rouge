# Preview (com.rougeos.Preview, apps/preview; task T2995), the system's viewer of
# pictures and PDFs (D168, D510), as a Flatpak on the framework's extension. It
# is in the TEST/dev image's own app installation (delivery/core.bst), beside
# Software and Notes, and in no product image. It is not in delivery/repo.bst,
# which makes what would be published: publishing it is not asked for.
#
# Built as delivery/notes.bst is, by the same steps (files/delivery/package-app),
# offline, from our repository at the commit kit/node-host.bst is pinned to: the
# refs are moved together. The framework's command (`kit-react package`) writes
# the whole package from the app's own declaration; nothing is added or edited
# here. It asks for a window and the graphics card, and says that it only shows
# files, so what a person opens with it is given for reading alone (D239):
# files/delivery/core/rights/com.rougeos.Preview. It has no folder of the
# person's and no helper of its own: pictures and PDF pages are read by the
# framework's.
# License texts: none. `kit-react package` writes them into the package's own
# files: the app's and those of the code in its bundle.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 466f14c7602ce0f1650c0a789d99143ee561f29c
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
    bash os-delivery/package-app apps/preview com.rougeos.Preview %{arch}

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
