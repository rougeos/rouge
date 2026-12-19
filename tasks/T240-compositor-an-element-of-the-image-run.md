---
id: T240
title: Compositor: an element of the image, run by the session's unit on the dev image
status: in-progress
owner: image agent
area: kit
created: 2026-12-19
updated: 2026-12-19T03:22Z
---

## Goal

Our compositor (desktop/compositor/, T236) as an element of the image, so that the dev image's session runs it instead of the example compositor, with nothing copied by hand: a BuildStream element that builds the crate with its crates vendored (the base system's cargo-vendor plugin), installed where the session's unit expects a compositor; the dev and TEST images' session unit pointing at it (the example compositor kept as a named alternative for the base system's own tests if its coordinator wants that); the build's time and memory on the hosted runner measured; and the VM test of the session passing with it. Every change under os/ and to the base workflows is agreed with the base system's coordinator first and made on a base/ branch; nothing is pushed there while a base run is in progress.

## Done when

- [ ] The proposal (element, where it installs, what the unit runs, what the base system's tests need) agreed with the base system's coordinator.
- [ ] A base/ branch builds the image with the element; build time and peak memory logged; the session's VM test passes with our compositor as the unit's program.
- [ ] Checked by the coordinator; merged by the base system's coordinator or with its word.

## Log

- 2026-12-19T03:21Z The proposal sent to the base system's coordinator: an element like the example compositor's (same dependencies, crates vendored by the base system's plugin, no patch of Smithay), installed as the unit's program in the TEST and dev images; the example compositor kept for the base system's own graphics tests; what ours lacks against it (an output scale option, Xwayland, a run on a real GPU). Waiting for its answer before any push.
- 2026-12-19T03:22Z started
- 2026-12-19T03:22Z assigned: image agent
- 2026-12-19T03:22Z The base system's coordinator agreed, in two stages. Stage one now, on base/compositor-element: the element rouge/compositor.bst (our repository as a git source pinned at a commit of main, crates vendored by the base system's plugin, same dependencies as the example compositor's element), in own-elements and in the TEST and dev stack, started by nothing; a lint check that no product image holds the binary; build time, peak memory and a check that the element's key does not move with unrelated changes. Stage two after their T237 is on main: 'rouge-session start USER --compositor anvil|rouge' (default the example compositor for now), the unit's variant without the wrapper, and one new session test with ours. The default flips to ours after the outside review (T239) and a run on real hardware, which the base system's coordinator does on the lab machine. The image agent does stage one.
