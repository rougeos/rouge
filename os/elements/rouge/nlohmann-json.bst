# nlohmann/json 3.12.0: headers that fcitx5's keyboard add-on is built with
# (task T2308). freedesktop-sdk has none. To build only: no file of it is in an
# image. It is compiled into libkeyboard's code, so its license text goes into
# the image with fcitx5 (rouge/typing.bst copies it from here). The release's
# own archive, which holds the headers and the build files and no test data.
kind: manual

sources:
- kind: tar
  url: github:nlohmann/json/releases/download/v3.12.0/json.tar.xz
  ref: 42f6e95cad6ec532fd372391373363b62a14af6d771056dbfc86160e6dfff7aa

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst

variables:
  strip-binaries: ''
  licensedir: '%{datadir}/licenses/rouge-typing/nlohmann-json'

config:
  configure-commands:
  - cmake -S . -B _build -G Ninja -DCMAKE_INSTALL_PREFIX="%{prefix}" -DJSON_BuildTests=OFF
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  - install -Dm644 LICENSE.MIT "%{install-root}%{licensedir}/LICENSE.MIT"
