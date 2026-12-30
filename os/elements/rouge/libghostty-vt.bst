# libghostty-vt 1.1.0, Ghostty's terminal engine as a library (T2734, T2721):
# the static library and its public headers, for the framework's native
# module to link. Build-time only: nothing of it is in an image by itself.
# Its licence texts are under /usr/share/licenses/rouge/libghostty-vt; the
# element that links it brings them into the image.
#
# From the release's two archives: the sources, and the packages they use,
# so that nothing is fetched while building. No compiled file is in either.
#
# The switches: ReleaseSafe (the library keeps its safety checks: it reads
# whatever a program prints), the processor's baseline, no SIMD (it needs a
# C++ compiler inside Zig, which ours has not), and no pictures in the
# terminal (the same, for their decoder).
#
# The library's own tests run here, in Debug. Left out: the compilation of
# <ghostty/vt.h> as C11, C23 and C++17, which Zig's own C compiler does; the
# same three are done below with clang (patches/ghostty/0002).
# And one assertion of one test (lib.tinyio, dirRealPathFile with a small
# buffer), which holds only where libc is linked, as it is not without SIMD
# (patches/ghostty/0003). The tests that the project itself skips in this
# build (kitty graphics among them) stay skipped.
kind: manual

sources:
- kind: tar
  url: ghostty:libghostty-vt/1.1.0/libghostty-vt-1.1.0.tar.gz
  ref: e6bc7f1299b57c74c61fbf8d8a05cc102974d0a848731dae568bb7a362eee570
- kind: tar
  url: ghostty:libghostty-vt/1.1.0/libghostty-vt-1.1.0-deps.tar.gz
  ref: a4165a3ad16193a0740eb77d1b1379d43cfd90f42d42a89bf74ce21794eb5ac8
  directory: .deps
# The two licence texts that uucode's LICENSE.md points to (Unicode's, for the
# data in its tables, and Bjoern Hoehrmann's, for its UTF-8 decoder): the
# release's archive of dependencies leaves them out.
- kind: remote
  url: github:jacobsandlund/uucode/raw/54d650cf37948552f0c3d8168903e5e8a16901b8/licenses/LICENSE_unicode
  ref: 1eda5a3b026870c737b22e8bcd4954338612c790db688242e003f41a4fa95175
  directory: .uucode-licenses
- kind: remote
  url: github:jacobsandlund/uucode/raw/54d650cf37948552f0c3d8168903e5e8a16901b8/licenses/LICENSE_Bjoern_Hoehrmann
  ref: de219cece932aad5a817bf763393d8d149d378a15d2ad5320e3331eac07626dd
  directory: .uucode-licenses
- kind: local
  path: patches/ghostty
  directory: .rouge-patches

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/patch.bst
- rouge/zig.bst

environment:
  ZIG_GLOBAL_CACHE_DIR: '%{build-root}/.zig-global'
  JOBS: '%{max-jobs}'

environment-nocache:
- JOBS

variables:
  zig: '%{libdir}/rouge-zig/zig'
  licensedir: '%{datadir}/licenses/rouge/libghostty-vt'
  vt-flags: >-
    --system .deps --prefix %{prefix} --prefix-lib-dir lib/%{gcc_triplet}
    -Demit-lib-vt -Dsimd=false -Dcpu=baseline
    -Dvt-features=-kitty-graphics

config:
  configure-commands:
  - |
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
    rm -r .rouge-patches

  build-commands:
  - DESTDIR="$PWD/.out" "%{zig}" build -j${JOBS} %{vt-flags} -Doptimize=ReleaseSafe
  # The library's own tests, in Zig's Debug mode and not as the library is
  # built: some of them call checks that exist only there, and do not compile
  # otherwise. So they say nothing about the ReleaseSafe archive; the link
  # check below is on the archive that is installed.
  - '"%{zig}" build test-lib-vt -j${JOBS} -Dtest-shards=${JOBS} %{vt-flags} --summary all'
  - |
    set -eu
    echo '#include <ghostty/vt.h>' > vt_h_test.c
    for std in c11 c23; do
      clang -std=$std -Wall -Wextra -Wpedantic -Werror -Iinclude -c vt_h_test.c -o vt_h_$std.o
    done
    clang++ -x c++ -std=c++17 -Wall -Wextra -Wpedantic -Werror -Iinclude -c vt_h_test.c -o vt_h_cpp.o
  # compiler_rt.o comes out of Zig's own linker without the note that says
  # its code needs no executable stack (the other object, straight from
  # clang, has it). Without it a GNU link on x86_64 gives the whole program
  # that links the archive an executable stack. Added here, and held by the
  # link below.
  - |
    set -eu
    a="$PWD/.out%{libdir}/libghostty-vt.a"
    mkdir .rt && cd .rt
    ar x "$a" compiler_rt.o
    # Zig writes mode 0 for a member of an archive.
    chmod 644 compiler_rt.o
    objcopy --add-section .note.GNU-stack=/dev/null --set-section-flags .note.GNU-stack=contents,readonly compiler_rt.o
    ar rD "$a" compiler_rt.o
  # The archive links with the system's compiler into a shared library with
  # nothing left undefined and no relocation in its code: what the
  # framework's module does with it.
  - >-
    clang -shared -Wl,-z,defs -Wl,-z,text -Wl,--fatal-warnings -o link-check.so
    -Wl,--whole-archive ".out%{libdir}/libghostty-vt.a" -Wl,--no-whole-archive -lm

  install-commands:
  - install -Dm644 -t "%{install-root}%{libdir}" ".out%{libdir}/libghostty-vt.a"
  - |
    cd ".out%{includedir}"
    find ghostty -type f -name '*.h' -exec install -Dm644 {} "%{install-root}%{includedir}/{}" \;
  - install -Dm644 -t "%{install-root}%{libdir}/pkgconfig" ".out%{libdir}/pkgconfig/libghostty-vt-static.pc"
  # Ghostty's own, those of the packages compiled into the library (uucode,
  # with the Unicode data its tables are made of) and Zig's (its standard
  # library and compiler runtime).
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - install -Dm644 .deps/uucode-0.2.0-ZZjBPm6FVgBcY-79AHV8ckQj86z0JwOyVyj89VeZrEiv/LICENSE.md "%{install-root}%{licensedir}/uucode/LICENSE.md"
  - install -Dm644 .uucode-licenses/LICENSE_unicode "%{install-root}%{licensedir}/uucode/LICENSE_unicode"
  - install -Dm644 .uucode-licenses/LICENSE_Bjoern_Hoehrmann "%{install-root}%{licensedir}/uucode/LICENSE_Bjoern_Hoehrmann"
  - install -Dm644 "%{libdir}/rouge-zig/LICENSE" "%{install-root}%{licensedir}/zig/LICENSE"

public:
  cpe:
    product: ghostty
