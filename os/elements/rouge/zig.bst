# Zig 0.17.1, to build with: freedesktop-sdk has no Zig. Only
# rouge/libghostty-vt.bst needs it today (the Terminal's engine, T2734). A
# tool of the build: no file of it is in an image (os/tools/image-absent and
# os/files/product-absent).
#
# Built from the release's own source package, which holds one compiled file,
# stage1/zig1.wasm; the build starts from it (D468). Without an LLVM of its
# own: the compiler writes LLVM bitcode, and freedesktop-sdk's clang makes
# the object (patches/zig). So it is Zig's first full stage (`zig2`), not the
# one its CMake build makes with LLVM linked in: it has no `zig cc`, no C
# compiler and no `zig version`.
#
# Two files of the source package are removed before anything is built: test
# inputs of the standard library's xz decoder which, unpacked, are small ELF
# programs (of x86 and SPARC). The build does not read them, and D468 allows
# one compiled file.
#
# License texts: none. A tool of the build; rouge/libghostty-vt.bst brings
# Zig's for what is compiled into the library.
kind: manual

sources:
- kind: tar
  url: ziglang:0.17.1/zig-0.17.1.tar.xz
  ref: 1e89bf06610b769a8c77676c6c8d54b093a0db60f4891f2f91014829012f0e24
- kind: local
  path: patches/zig
  directory: .rouge-patches

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/patch.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# The `clang` that makes every object.
- freedesktop-sdk.bst:components/llvm.bst

variables:
  zigdir: '%{libdir}/rouge-zig'

config:
  configure-commands:
  - |
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
    rm -r .rouge-patches
  # Without -f: a release that moves them fails here and is looked at.
  - rm lib/std/compress/xz/testdata/good-1-x86-lzma2.xz lib/std/compress/xz/testdata/good-1-sparc-lzma2.xz

  build-commands:
  - cc -o bootstrap bootstrap.c
  - ./bootstrap

  install-commands:
  - install -Dm755 zig2 "%{install-root}%{zigdir}/zig"
  - cp -a lib "%{install-root}%{zigdir}/lib"
  - install -Dm644 LICENSE "%{install-root}%{zigdir}/LICENSE"

public:
  cpe:
    product: zig
