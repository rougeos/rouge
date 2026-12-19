# Node (task T231): the `node` program, built from Node's release source
# tarball, for the desktop's shell and apps, which run their interface on
# Node. freedesktop-sdk has no Node element. Today in the TEST image only
# (oci/test/stack.bst); whether the product carries it is the desktop's
# question.
#
# Linked against the image's own ICU (full data), OpenSSL, zlib (zlib-ng in
# its zlib mode), Brotli, c-ares and nghttp2. Node's own copies are kept of
# what freedesktop-sdk lacks or has older (zstd, libuv, simdjson, simdutf,
# ada, llhttp, uvwasi and the rest), of V8 and the libraries V8 pins (abseil,
# highway), and of SQLite, which the desktop asked to keep as Node ships it.
# Which is which, and why, is in os/docs/node.md.
#
# No npm, corepack or npx: the `node` binary only (the desktop's choice).
# The headers go to the devel domain, which no image includes; a native
# module is built against them by test/node-addon.bst.
#
# Its build key depends only on this file, freedesktop-sdk's elements it
# builds with, and the project's options and variables; it is kept in
# GitHub's cache in an entry of its own (base.yml, own-ARCH-node-...).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/ninja.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# Temporal in V8 is written in Rust; its crates are vendored in the tarball
# (deps/crates/vendor), so cargo builds offline.
- freedesktop-sdk.bst:components/rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/icu.bst
- freedesktop-sdk.bst:components/openssl.bst
- freedesktop-sdk.bst:components/zlib.bst
- freedesktop-sdk.bst:components/brotli.bst
- freedesktop-sdk.bst:components/c-ares.bst
- freedesktop-sdk.bst:components/libnghttp2.bst

sources:
# https://nodejs.org/dist/v26.15.0/SHASUMS256.txt
- kind: tar
  url: nodejs:v26.15.0/node-v26.15.0.tar.xz
  ref: b41e7fba2d7ecb25d3a6155bb6a4308023ac1df783e05ae078d3e24340235f4b

variables:
  # No debug information: V8 with -g needs several times the memory and
  # disk to build and link, and nothing would use the debug domain.
  debug_flags: ''
  # Parallel compile jobs, from the memory available when the compile
  # starts: one job per 3.5 GB above a 3 GB reserve, at least one, at most
  # the cores. V8's largest units take up to 2.7 GB each with GCC 16
  # (maglev-graph-builder.cc, compiler/pipeline.cc, maglev-compiler.cc;
  # measured on aarch64, 2026-12-19); at -j4 on a 16 GB runner the
  # kernel's memory killer stopped the build on both architectures (base
  # run 50427159621). On a standard runner this gives 3 jobs.
  node-job-mb: 3584
  node-reserve-mb: 3072

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'

config:
  configure-commands:
  - |
    ./configure \
      --prefix=%{prefix} \
      --ninja \
      --without-npm \
      --with-intl=system-icu \
      --shared-openssl \
      --shared-zlib \
      --shared-brotli \
      --shared-cares \
      --shared-nghttp2 \
      --v8-enable-temporal-support

  build-commands:
  # The least memory available during the compile, sampled every 5 s from
  # the machine's /proc/meminfo (the sandbox sees the host's), and the
  # compile's own time: both printed in this element's build log.
  # The cores come from nproc: this does not honour a max-jobs set in
  # BuildStream's configuration (MAXJOBS is not in this element's
  # environment; setting it would move Node's key and cost a cold build).
  # The memory rule is what bounds the compile.
  - |
    avail_mb=$(( $(awk '/^MemAvailable:/ { print $2 }' /proc/meminfo) / 1024 ))
    jobs=$(( (avail_mb - %{node-reserve-mb}) / %{node-job-mb} ))
    cores=$(nproc)
    [ "${jobs}" -ge 1 ] || jobs=1
    [ "${jobs}" -le "${cores}" ] || jobs=${cores}
    # cargo (V8's Temporal crates) runs inside ninja: same bound.
    export CARGO_BUILD_JOBS=${jobs}
    min_file="%{build-root}/.mem-min"
    awk '/^MemAvailable:/ { print $2 }' /proc/meminfo > "${min_file}"
    ( while [ -e "${min_file}" ] && kill -0 $$ 2>/dev/null; do
        m=$(awk '/^MemAvailable:/ { print $2 }' /proc/meminfo)
        [ "${m}" -lt "$(cat "${min_file}")" ] && echo "${m}" > "${min_file}"
        sleep 5
      done ) &
    t0=$(date +%s)
    case "${jobs}" in ''|*[!0-9]*|0) echo "no job count: '${jobs}'" >&2; exit 1 ;; esac
    echo "rouge-node-build: starting with jobs=${jobs} cores=${cores} mem_available_at_start_mb=${avail_mb}"
    ninja -C out/Release -j "${jobs}" node
    echo "rouge-node-build: jobs=${jobs} cores=${cores} mem_available_at_start_mb=${avail_mb} compile_seconds=$(( $(date +%s) - t0 )) min_mem_available_kb=$(cat "${min_file}") mem_total_kb=$(awk '/^MemTotal:/ { print $2 }' /proc/meminfo)"
    rm -f "${min_file}"

  install-commands:
  - install -Dm755 out/Release/node "%{install-root}%{bindir}/node"
  # The headers, for a native module built against this Node (devel domain).
  - python3 tools/install.py install --headers-only --dest-dir "%{install-root}" --prefix "%{prefix}" --silent
  - install -Dm644 LICENSE "%{install-root}%{datadir}/licenses/rouge/nodejs/LICENSE"

public:
  cpe:
    vendor: nodejs
    product: node.js
