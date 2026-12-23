---
id: T1003
title: Store — Where the catalog reader should run
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T19:53Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T508
---

## Goal

Choose where the Store reads its local catalog. The reader decompresses the catalog and turns its XML into listings. Its output controls which information the Store shows for each build.

Kit T992 compared packaging and stopping each option. T1000 measured the same reader with two local catalogs. Q522 separately covers saving a search index across launches.

## Choice

Should the Store read catalogs in a WebAssembly worker or ship a native helper for each processor?

I recommend the worker if the OS build supports it. One module works on both processors and ends when the Store closes. The prototype limits its own memory and receives just the catalog bytes.

The native helper was faster on the same Mac. It returned the first 24 matches in 206–227 ms. A fresh worker with WebAssembly took 299–307 ms, or 258–275 ms with the module reused. Both returned identical listings. These are local trials without drawing the Store.

A native helper needs separate packaging, memory limits and shutdown handling. Either way we can keep working on search and catalog updates.

1. Prefer WebAssembly if the OS build supports it. Otherwise use a native helper.
2. Ship a native helper for the faster read.
3. Compare both in a Linux app before choosing.

Lean: 1

## Done when

- [ ] Record the packaging choice, including what should happen if the build cannot produce the chosen format.
- [ ] Route the package support to Kit and the build input to OS. Keep a test of the signed Store on both architectures.

## Log

- 2026-12-23T19:53Z started
- 2026-12-23T19:53Z asked: Should the Store read catalogs in a WebAssembly worker or ship a native helper for each processor? I recommend the worker if the OS build supports it. One module works on both processors and ends when the Store closes. The prototype limits its own memory and receives just the catalog bytes. The native helper was faster on the same Mac. It returned the first 24 matches in 206–227 ms. A fresh worker with WebAssembly took 299–307 ms, or 258–275 ms with the module reused. Both returned identical listings. These are local trials without drawing the Store. A native helper needs separate packaging, memory limits and shutdown handling. Either way we can keep working on search and catalog updates. (1: Prefer WebAssembly if the OS build supports it. Otherwise use a native helper.; 2: Ship a native helper for the faster read.; 3: Compare both in a Linux app before choosing.)
