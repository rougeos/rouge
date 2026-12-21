---
id: T335
title: Node on 16 KiB pages: V8 fails at start
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:51Z
---

## Goal

Node starts on a kernel with 16 KiB pages, so that the desktop's pieces run on Apple Silicon Macs.

Seen by the Mac work's coordinator on 2026-12-21, on an M1 laptop started from our arm64 dev image with its 16 KiB kernel: /usr/bin/node (26.15.0, our element) ends at start with a fatal check of V8 inside the creation of its isolate ('Check failed: 0 == ret'), so the background piece crashed four times and was left stopped. With --jitless, node starts.

Everything else of the image ran there: the start-up, the machine's secret, an account, our compositor on the laptop's screen.

No test of ours runs Node on 16 KiB pages: the pages16k variant's job builds and checks its image and starts nothing in it.

## Done when

- [ ] The failure seen in a VM on 16 KiB pages (the pages16k variant's image, under the Mac's hypervisor), and its cause named in V8's or Node's source or in our build of it Node starts there with its JIT, and the desktop's background piece starts; the fix is in our element or its configuration, not a patch of freedesktop-sdk A check that fails before the fix and passes after it runs where a 16 KiB kernel is available, and its place in CI is proposed

## Log

- 2026-12-21T10:51Z Coordinator: closed as a duplicate, minutes after it was made: the desktop's coordinator had taken the same finding as T334, with the agent that wrote the Node element, on branch base/node-16k. The work and its log are there; what is mine in it (the merge, and where a check on a 16 KiB kernel runs in CI) is followed from T334
- 2026-12-21T10:51Z done
