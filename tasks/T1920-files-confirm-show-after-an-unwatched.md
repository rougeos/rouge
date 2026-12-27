---
id: T1920
title: Files — Confirm Show after an unwatched folder finishes its read
status: in-progress
owner: Files request agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:35Z
blocked: Waiting for Kit to test c6dc45250 on both Linux architectures and land it after the preceding pair.
parent: T1918
---

## Goal

Files can display a requested item and report no confirmation if a folder watch was refused. In T1918 the frame arrived during the automatic read at mount. Reuse only that read when validating a positive acknowledgment. Keep the original request deadline and cancel immediately if the request or window ends.

Check again that the intended window, exact listing, visit and selected item still match. Keep the working watch path unchanged. Account for the pending folder cache and visit changes in T1891 and T1913.

## Done when

- [x] The stable row earns confirmation in either order of the read and frame. A working watch needs no extra wait and a negative frame never earns confirmation.
- [ ] The two replacement cases, a new visit, a different window, Close, cancellation and request expiry cannot produce a false confirmation. Reuse the recorded launcher cases and check both Linux targets.

## Log

- 2026-12-27T02:37Z started: Replaying the T1918 request against the combined T1891 and T1913 code. Limiting the change to confirmation of a presented selection while the existing read is pending.
- 2026-12-27T02:39Z The combined launcher, window state and folder cache match T1918 byte for byte. T1891 already provides removable waiters on one read. Reusing those also lets a canceled request release its slot immediately.
- 2026-12-27T02:40Z The new Files table regression fails on the unchanged pair. The early positive frame gets an answer while the mount read is held.
  - Memory pressure rose before the patched check. Reviewing how to exclude later retries while paused.
- 2026-12-27T02:42Z The patched table regression passes both frame orders and rejects a changed item, a negative frame and an ended turn. The request uses the original proof and one lookup.
  - A separate recording host passed all 14 cases, including the six T1918 traces. Close, cancellation, a simulated deadline and local navigation all removed the waiter before the held read finished. A later preload was never joined.
- 2026-12-27T02:42Z checked: The stable row earns confirmation in either order of the read and frame. A working watch needs no extra wait and a negative frame never earns confirmation.
- 2026-12-27T02:43Z The focused table check failed twice before the fix and passed twice with it. The existing shared thumbnail cancellation check passed. Both directions of the patch apply cleanly to the combined copies.
  - Review patch and steps are in build/t1920. The second item stays open for native Linux arm64 and x86_64 checks, including the frame, identities and real request deadline.
- 2026-12-27T02:48Z I read the selection and cancellation paths, checked the patch against the combined 1ec1f6959 revision and signed c6dc45250. Kit has the commit for its next run.
  - The Files table regression, 88 launch, 48 saved window and 36 folder cache cases passed on the Mac. Type checking passed. 35 platform cases await Linux.
- 2026-12-27T02:48Z blocked: Waiting for Kit to test c6dc45250 on both Linux architectures and land it after the preceding pair.
- 2026-12-27T03:35Z Kit confirmed c6dc45250 in combined run 37 with T1932. The checks will run on hosted machines.
