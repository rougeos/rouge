# Node in the image

Node is built from its release source by our element `rouge/nodejs.bst` (task T231), because freedesktop-sdk has no Node element and the image takes nothing prebuilt. The desktop's shell and apps run their interface on it. Today it is in the TEST image only (`oci/test/stack.bst`); whether the product carries Node is the desktop's question.

## What is installed

- `/usr/bin/node`, and Node's licence under `/usr/share/licenses/rouge/nodejs/`. No npm, npx or corepack (the desktop's choice: the `node` binary only).
- The headers, under `/usr/include/node`, in the devel domain, which no image includes. They are there for an element that builds a native module against this Node: `test/node-addon.bst` does so for the test. The desktop's own module uses N-API through bindings that carry their own declarations and needs none of them.
- Parallel compile jobs come from the memory available when the compile starts (one per 3.5 GB above a 3 GB reserve, capped at the cores): V8's largest units take up to 2.7 GB each with GCC 16, and four jobs on a 16 GB runner were stopped by the kernel's memory killer on both architectures. In CI, Node is built alone, in a step of its own before the rest of the image.
- Built as Node's release builds are in what an app sees: the inspector built in, Temporal on (V8's Temporal is Rust; its crates are vendored in Node's tarball and built offline with freedesktop-sdk's Rust), full ICU data, no pointer compression, no shared libnode, Node's own start-up snapshot.

## Shared with the image, and bundled

| Library | | Why |
| --- | --- | --- |
| ICU | shared (`--with-intl=system-icu`) | freedesktop-sdk's ICU 78.3 is the version Node 26.15.0 carries, with every locale's data. Node's own would be its small build plus about 30 MB of data in the binary |
| OpenSSL | shared | freedesktop-sdk's 3.5.9; Node carries 3.5.10, the same long-term series |
| zlib | shared | freedesktop-sdk's zlib is zlib-ng 2.3.3 in its zlib mode |
| Brotli | shared | freedesktop-sdk's 1.2.1 is Node's |
| c-ares | shared | freedesktop-sdk's 1.34.9 is Node's |
| nghttp2 | shared | freedesktop-sdk's 1.70.0 against Node's 1.71.0; a stable interface, which distributions share the same way |
| SQLite | bundled | the desktop's data layer opens its databases through `node:sqlite`, and the desktop asked for Node's own copy (3.54.1) over a surprise from the image's build options; freedesktop-sdk's is 3.53.4 |
| zstd | bundled | freedesktop-sdk's is 1.5.7, Node is built and tested with 1.6.0 |
| nghttp3, ngtcp2 | not built | only for QUIC, which is off in Node's default build; freedesktop-sdk's ngtcp2 has only its GnuTLS crypto, and Node needs OpenSSL's |
| abseil, highway | bundled | V8's own pins; V8 is tested only with them |
| libuv, simdjson, simdutf, ada, llhttp, uvwasi, nbytes, merve, histogram, LIEF, V8 | bundled | not in freedesktop-sdk |
| libffi | not built | `node:ffi` is off in Node's default build |

Nothing of freedesktop-sdk's is patched. To share another library, check that freedesktop-sdk has it at a version Node supports, add the `--shared-<name>` flag and the element to `depends`.

## What it costs

Measured on GitHub's standard runners (4 cores, 16 GB), base run 50442933119, 2026-12-19, Node built alone:

| | x86_64 | aarch64 |
| --- | --- | --- |
| Parallel jobs (from memory, see the element) | 3 | 3 |
| MemAvailable when the compile starts | 14.0 GB | 14.5 GB |
| Least MemAvailable during the compile | 8.2 GB | 7.7 GB |
| Compile (ninja) | 81 min (4861 s) | 92 min (5522 s) |
| The step "Build Node alone", cold | 82 min | 93 min |
| Artifact in GitHub's cache (`own-ARCH-node-...`) | 139 MB on disk, 0.04 GB stored | 181 MB on disk, 0.04 GB stored |

The largest compile units are V8's, up to 2.7 GB each with GCC 16 (`maglev-graph-builder.cc`, `compiler/pipeline.cc`, `maglev-compiler.cc`; measured on aarch64 in a build machine). The `node` binary is 82 MB on x86_64 (the official build is 153 MB: its ICU data alone is about 30 MB), and starts and exits (`node -e 0`) in 58 ms in the TEST VM under QEMU. The headers are 1.7 MB and stay out of the image.

Two earlier runs (50427159621, 50442031757) were stopped by the kernel's memory killer a few minutes into the compile: `MAXJOBS` is not set in BuildStream's sandbox for an element that does not set it itself, so ninja ran without a bound. The element takes the cores from `nproc` and refuses an empty job count.

With the entry restored, the step takes seconds: 29 s on x86_64 and 30 s on aarch64 in base run 50458811150, whose image jobs took 18 and 17 minutes in all.

What it adds to the TEST image, Node and the Noto fonts together (against main's base run 50457118931): 290 MB on x86_64 (124 MB compressed) and 285 MB on aarch64 (121 MB compressed). The fonts are about 210 MB of that: `/usr/share/fonts/noto` (Noto and Noto CJK) is 197 MB and `noto-emoji` 11 MB. The product images are unchanged, byte for byte.

One known cost of the cache key: it hashes `rouge/nodejs.bst` as a file, so an edit that leaves BuildStream's key alone (a comment) still saves the same artifact again under a new key, about 0.04 GB per architecture; the older entry is pruned.

## How it is cached

Node's artifact has a GitHub cache entry of its own, `own-ARCH-node-<hash>`, as the kernel has (`base.yml`): the hash covers what decides its build, which is `rouge/nodejs.bst`, `os/include/aliases.yml` and the freedesktop-sdk key (the junction, the plugin junctions and `project.conf` without our local plugins' block). The entry is restored by the prefix `own-ARCH-node-`, so a branch's first run takes main's, and saved under the kernel's guards: never empty, never from a cancelled run, and after a failed build only if Node itself built. `os/tools/own-elements ... node` names the element; it is not in the entry of our other elements, which is saved again at every change under `os/`.

Its BuildStream key depends on its own file, the freedesktop-sdk elements it builds with and links, and the project's variables; not on our other elements or the kernel and accounts options (checked with `bst show`). So a freedesktop-sdk update moves it, and Node is built again, once per architecture.

## Moving the version

1. Take the new release's `node-vX.Y.Z.tar.xz` line from `https://nodejs.org/dist/vX.Y.Z/SHASUMS256.txt` and put the URL and sha256 in the element's source.
2. Compare the libraries Node bundles (`deps/`) with freedesktop-sdk's: a library freedesktop-sdk has at an older series than Node's stays bundled.
3. Move `NODE_VERSION` in `os/tests/integrity.py` (test N1), and the version kit pins (`kit/tests/ci/setup-fedora.sh`), together.
4. The run builds Node again on both architectures (see the costs above) and saves a new entry.
