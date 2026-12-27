---
id: T1783
title: Installer: an unsigned registry image is refused before the erase
status: in-progress
owner: t1571-zstd
area: os
created: 2026-12-26
updated: 2026-12-27T02:20Z
blocked: the eighth joint branch on main: the branch is read and accepted, and pushes after it
parent: T1558
---

## Goal

rouge-install, installing from a registry, refuses an unsigned image before the disk is erased.

Today the image's policy is applied by skopeo's copy, which runs after the erase: the copy needs the target's space.

No skopeo command asks the policy without copying. The image proxy's OpenImage does (bootc pulls through it), which is a small protocol client of its own.

The installation from the stick copies its own system and does not go through this.

## Done when

- [ ] An image the policy refuses leaves the disk untouched, with a unit test.

## Log

- 2026-12-27T00:32Z assigned: t1571-zstd
- 2026-12-27T00:36Z started
- 2026-12-27T00:39Z Built on base/zstd-layers, committed, not pushed. rouge-install asks the image policy through skopeo's image proxy before the question, so a refused image stops with nothing written.
  - The unit test with a refused image passes. The check of the proxy against the real skopeo needs Linux and runs in the lint job after the push.
- 2026-12-27T00:40Z Read and accepted: the image's policy is asked before the question and before any write. It goes in together with T1571.
- 2026-12-27T02:20Z blocked: the eighth joint branch on main: the branch is read and accepted, and pushes after it
