---
id: T334
title: Node on the image stops at start on 16 KiB pages (Apple Silicon): V8's isolate set-up fails
status: in-progress
owner: image agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:50Z
---

## Goal

Seen by the Mac coordinator on the first boot of the dev image on real Apple Silicon hardware (2026-12-21): the image's Node (our element, built from source) stops at start on a kernel with 16 KiB pages, inside V8's isolate set-up ('Check failed: 0 == ret'). The background piece crashed four times and was left stopped. With --jitless the same binary starts.

So nothing of the desktop written in TSX runs on a Mac, and on any arm64 machine with 16 KiB pages. It was never seen in our VMs, which use 4 KiB pages.

Node on the image starts and runs our pieces on arm64 kernels with 4 KiB and with 16 KiB pages, with the JIT on.

## Done when

- [ ] Reproduced without the Mac: the image's Node in a VM whose kernel has 16 KiB pages (the base system's 16 KiB variant), failing the same way
- [ ] The cause named: which build setting or V8 assumption (the code range, the page size V8 is built for, pointer compression, the sandbox), with the upstream reference
- [ ] Fixed in the element, pinned, with what it costs (build time, size, speed) stated
- [ ] A check in the image's tests that fails before: Node starts and runs a script with the JIT on under a 16 KiB kernel; and it still passes at 4 KiB
- [ ] The Mac coordinator has seen the background piece draw on the hardware
