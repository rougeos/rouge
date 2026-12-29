# FFmpeg's own H.264, H.265 and AAC decoders, and nothing else of FFmpeg, for
# rouge-media (os/services/media; T2628, D479). Libraries in the service's
# private folder; no other program of the image sees them.
#
# The source is the one of the junction's components/ffmpeg.bst, written again
# here (from FFmpeg's mirror on GitHub: a new alias in include/aliases.yml would
# move the workflows' cache keys for the kernel and Node): an include of their element cannot be read from another project (its
# variables are expanded without its own). os/tools/media-ffmpeg-check holds
# the two equal, commit and patches, and fails the image job in its first
# minutes when the junction moves FFmpeg: then copy their `sources:` here, and
# the checks below judge the new build.
kind: manual
description: FFmpeg's H.264, H.265 and AAC decoders alone, without the GPL, for rouge-media

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-autotools.bst

(?):
# The x86_64 decoders' assembly; aarch64 uses the compiler's own assembler.
- arch == "x86_64":
    build-depends:
      (>):
      - freedesktop-sdk.bst:components/nasm.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

sources:
- kind: git_repo
  url: github:FFmpeg/FFmpeg.git
  track: n8.*
  exclude:
  - '*-dev'
  ref: n8.1.4-0-gb591b1fc0f69af869a2462963b96ef8aeeb456b6
- kind: local
  path: files/services/media/check-ffmpeg.c
  directory: check

variables:
  name: rouge-media
  licensedir: '%{datadir}/licenses/%{name}'
  private: '%{libexecdir}/%{name}'
  # Stripped here, without BuildStream's copy of the sources' debug files,
  # which is outside what a service's element may install.
  strip-binaries: strip --strip-unneeded "%{install-root}%{libexecdir}/%{name}"/lib/*.so.*.*

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

public:
  bst:
    split-rules:
      devel:
        (>):
        - '%{libexecdir}/rouge-media/include/**'
        - '%{libexecdir}/rouge-media/lib/pkgconfig/**'
        - '%{libexecdir}/rouge-media/lib/*.so'

config:
  configure-commands:
  - >-
    ./configure --prefix="%{private}" --libdir="%{private}/lib" --incdir="%{private}/include"
    --optflags="${CFLAGS}" --extra-ldflags="${LDFLAGS}" --disable-stripping
    --disable-everything --disable-autodetect --disable-programs --disable-doc --disable-network
    --disable-avdevice --disable-avfilter --disable-avformat --disable-swscale --disable-swresample
    --enable-shared --disable-static --enable-pthreads
    --enable-decoder=h264,hevc,aac
  build-commands:
  - make -j "${MAXJOBS}"
  install-commands:
  - make DESTDIR="%{install-root}" install
  - rm -r "%{install-root}%{private}/share"
  # Exactly the three decoders, nothing that reads a file or the network, and
  # the LGPL: asked of the library that was built.
  - |
    lib="%{install-root}%{private}/lib"
    cc -Wall -Werror -o check-it check/check-ffmpeg.c -I"%{install-root}%{private}/include" -L"$lib" -lavcodec -lavutil
    LD_LIBRARY_PATH="$lib" ./check-it
  # The libraries it loads are its own two and the C library's: nothing of
  # another licence came in by detection.
  - |
    for so in "%{install-root}%{private}"/lib/*.so.*; do
      [ -L "$so" ] && continue
      for need in $(readelf -d "$so" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do
        case "$need" in
          libavutil.so.*|libc.so.*|libm.so.*|libpthread.so.*|ld-linux*) ;;
          *) echo "$so needs $need" >&2; exit 1 ;;
        esac
      done
    done
  - install -Dm644 -t "%{install-root}%{licensedir}/ffmpeg" COPYING.LGPLv2.1 LICENSE.md
