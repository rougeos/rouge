---
id: T1783
title: Installer: an unsigned registry image is refused before the erase
status: done
owner: t1571-zstd
area: os
created: 2026-12-26
updated: 2026-12-27T08:56Z
parent: T1558
---

## Goal

rouge-install, installing from a registry, refuses an unsigned image before the disk is erased.

Today the image's policy is applied by skopeo's copy, which runs after the erase: the copy needs the target's space.

No skopeo command asks the policy without copying. The image proxy's OpenImage does (bootc pulls through it), which is a small protocol client of its own.

The installation from the stick copies its own system and does not go through this.

## Done when

- [x] An image the policy refuses leaves the disk untouched, with a unit test.

## Log

- 2026-12-27T00:32Z assigned: t1571-zstd
- 2026-12-27T00:36Z started
- 2026-12-27T00:39Z Built on base/zstd-layers, committed, not pushed. rouge-install asks the image policy through skopeo's image proxy before the question, so a refused image stops with nothing written.
  - The unit test with a refused image passes. The check of the proxy against the real skopeo needs Linux and runs in the lint job after the push.
- 2026-12-27T00:40Z Read and accepted: the image's policy is asked before the question and before any write. It goes in together with T1571.
- 2026-12-27T02:20Z blocked: the eighth joint branch on main: the branch is read and accepted, and pushes after it
- 2026-12-27T03:25Z The lint check of the image proxy was red on Ubuntu 24.04's skopeo 1.13: its proxy asks the system's policy and ignores the test's own (skopeo changed that in 1.14). The unit test now asks it only from 1.14 and prints a skip line otherwise.
  - The proof on an image is new in the update tests' I1: with a policy asking a signature of the test registry, rouge-install refuses the unsigned image before the erase, and the targets' disk hashes stay unchanged. It has not run yet. Committed on base/zstd-layers, not pushed.
- 2026-12-27T05:17Z blocked: In the ninth joint branch; its full run 52061671260 is under way. Then it is merged.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z checked: An image the policy refuses leaves the disk untouched, with a unit test.
- 2026-12-27T08:56Z done

## Result

On main since 2026-12-27 (cea48e6ac). An image the policy refuses is said before anything is written; test I1 shows the disk unchanged (52081250835).
