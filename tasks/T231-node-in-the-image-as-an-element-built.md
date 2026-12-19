---
id: T231
title: Node in the image, as an element built from source
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T01:44Z
---

## Goal

Node is in our image as an element of ours built from its pinned source, so that the desktop's shell and apps start on the image with nothing copied in by hand

## Done when

- [ ] An element builds Node 26.15.0 (the version the desktop's checks pin) from source on x86_64 and aarch64 in CI, using the image's own libraries where Node supports it (ICU, OpenSSL, zlib, Brotli and the others freedesktop-sdk has), with the time, the peak memory and the installed size measured
- [ ] The TEST image carries it, and a test starts node, loads a native module built against it and reports the version and the module ABI
- [ ] The run's time with the element cached is unchanged, and the cold build's cost is written down with where it is cached
- [ ] Read by the coordinator, merged, and the desktop's coordinator told

## Log

- 2026-12-19T01:32Z started
- 2026-12-19T01:32Z started
- 2026-12-19T01:32Z From the desktop's coordinator: the node binary alone (no npm, corepack or npx); its native module uses N-API only and needs no headers; node:sqlite must work (Node's bundled SQLite kept), with worker_threads, net, crypto, zlib, fs, child_process and createRequire; full ICU data; no pointer compression; no shared libnode. Passed to the agent as requirements
- 2026-12-19T01:35Z Read the brief and the desktop coordinator's answers; Node 26.15.0 source tarball checked against the official SHASUMS256 (xz, b41e7fba...); compared its bundled libraries with freedesktop-sdk 26.08.6's: ICU 78.3, OpenSSL 3.5 (fdsdk 3.5.9, Node's 3.5.10), Brotli 1.2.1, c-ares 1.34.9, zlib (zlib-ng compat), nghttp2 (1.70 vs 1.71) to share; zstd (fdsdk 1.5.7, Node 1.6.0), libuv, simdjson, simdutf, ada, llhttp, uvwasi, abseil and highway (V8's), ngtcp2/nghttp3 (QUIC off) and SQLite (desktop's choice) bundled. Temporal needs Rust (crates vendored in the tarball): building with fdsdk's Rust.
- 2026-12-19T01:39Z Element rouge/nodejs.bst written (tar source pinned by sha256, ninja, -j at most 4, no debug info, node binary + headers in the devel domain, no npm/corepack), test/node-addon.bst (N-API 8 addon built against the installed headers, check script), TEST stack carries both and noto-fonts, noto-cjk, noto-emoji; integrity test N1 in the memory group; Node gets a GitHub cache entry of its own, own-ARCH-node-<hash of its file, aliases.yml and the freedesktop-sdk key>, with the kernel's save guards. Checked locally: the BuildStream key of rouge/nodejs.bst (b1b34077...) is the same with other kernel/accounts options and after unrelated changes under os/ (a file of the memory tests, accounts.bst); source fetched. The check script passes on a Mac Node 26.15.1 with a JS stand-in for the addon. Now: configure plus a few objects that touch the shared libraries, in the build machine.
- 2026-12-19T01:44Z Local checks in the build machine (aarch64, bst shell --build): configure succeeds with the shared libraries; the objects that use them (cares_wrap, node_http2, node_i18n, node_zlib, node_sqlite, crypto_context, crypto_tls, inspector_agent) compile with freedesktop-sdk's GCC 16.2 against its headers; V8's Temporal crates build offline with its cargo 1.100 in 44 s; the headers install in 1.7 MB and the test addon compiles against them (one fault found and fixed there: NAPI_MODULE_INIT takes no argument). Commit 848802ca pushed to base/node: first base run, cold Node on both architectures.
