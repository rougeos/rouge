---
id: T231
title: Node in the image, as an element built from source
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T01:32Z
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
