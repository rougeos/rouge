# Minimal build-only arm-none-eabi cross-binutils + C-only cross-GCC (T603).
#
# Built exclusively as a build tool for variants/apple/avd-fw.bst (Cortex-M3
# open-source AVD firmware), because freedesktop-sdk 26.08's aarch64 LLVM only
# enables the AArch64, AMDGPU, and BPF targets. Never enters any runtime image
# (build-depends only, no runtime depends, cached separately in CI).
#
# Pinned to the same GCC 16.2.0 / GMP 6.3.0 / MPFR 4.2.2 / MPC 1.4.1 versions
# as freedesktop-sdk 26.08 plus GNU binutils 2.45 (official GNU release tarballs).
# License texts: none. A compiler that only builds; it enters no image.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-autotools.bst
- freedesktop-sdk.bst:components/bison.bst
- freedesktop-sdk.bst:components/flex.bst

sources:
- kind: tar
  url: gnu:binutils/binutils-2.45.tar.xz
  directory: binutils
  ref: c50c0e7f9cb188980e2cc97e4537626b1672441815587f1eab69d2a1bfbef5d2
- kind: tar
  url: gnu:gcc/gcc-16.2.0/gcc-16.2.0.tar.xz
  directory: gcc
  ref: e6738e29597f733270731aa90600f37ffdc045079dfc27ec7e8192cc81085c3e
- kind: tar
  url: gnu:gmp/gmp-6.3.0.tar.xz
  directory: gcc/gmp
  ref: a3c2b80201b89e68616f4ad30bc66aee4927c3ce50e33929ca819d5c43538898
- kind: tar
  url: gnu:mpfr/mpfr-4.2.2.tar.xz
  directory: gcc/mpfr
  ref: b67ba0383ef7e8a8563734e2e889ef5ec3c3b898a01d00fa0a6869ad81c6ce01
- kind: tar
  url: gnu:mpc/mpc-1.4.1.tar.xz
  directory: gcc/mpc
  ref: 91204cd32f164bd3b7c992d4a6a8ce6519511aadab30f78b6982d0bf8d73e931

environment:
  MAXJOBS: '%{max-jobs}'
  CFLAGS: '-O2'
  CXXFLAGS: '-O2'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  cross-prefix: '/usr/lib/rouge-cross/arm-none-eabi'

config:
  build-commands:
  - |
    set -eu
    mkdir -p build-binutils build-gcc
    cd build-binutils
    ../binutils/configure \
      --target=arm-none-eabi \
      --prefix="%{cross-prefix}" \
      --disable-nls \
      --disable-werror \
      --disable-gprofng \
      --disable-gdb \
      --disable-sim \
      --disable-doc \
      MAKEINFO=true
    make -j"${MAXJOBS}"
    make DESTDIR="%{build-root}/stage" install
  - |
    set -eu
    export PATH="%{build-root}/stage%{cross-prefix}/bin:${PATH}"
    cd build-gcc
    ../gcc/configure \
      --target=arm-none-eabi \
      --prefix="%{cross-prefix}" \
      --enable-languages=c \
      --without-headers \
      --disable-shared \
      --disable-threads \
      --disable-libssp \
      --disable-libgomp \
      --disable-libquadmath \
      --disable-libatomic \
      --disable-multilib \
      --disable-nls \
      --disable-bootstrap \
      --disable-libstdcxx \
      --disable-docs \
      --with-cpu=cortex-m3 \
      --with-mode=thumb \
      MAKEINFO=true
    make -j"${MAXJOBS}" all-gcc
    make DESTDIR="%{build-root}/stage" install-gcc

  install-commands:
  - |
    set -eu
    cp -a "%{build-root}/stage/." "%{install-root}/"
    [ -x "%{install-root}%{cross-prefix}/bin/arm-none-eabi-gcc" ]
    [ -x "%{install-root}%{cross-prefix}/bin/arm-none-eabi-objcopy" ]
