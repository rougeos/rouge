---
id: T240
title: Compositor: an element of the image, run by the session's unit on the dev image
status: in-progress
owner: image agent
area: kit
created: 2026-12-19
updated: 2026-12-19T05:35Z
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
- 2026-12-19T03:31Z Element written: os/elements/rouge/compositor.bst (our repository at a8b0d254, a main commit after 9e975c82, then cargo-vendor on desktop/compositor/Cargo.toml, ref f917fd48...; Smithay comes from that lock file at 82b88fd, the commit anvil's sources pin; a comment says the two move together). Same build-depends and depends as test/anvil.bst minus its patch tool; installs /usr/libexec/rouge-compositor and licences (ours, Smithay's). Carried by oci/test/stack.bst only, listed in own-elements, started by nothing. Lint: rouge-test lists the binary; each product image must not have /usr/libexec/rouge-compositor. base.yml gets the branch name in on.push.branches (on this branch only, as os/docs/ci.md says). Local measured build in the BuildStream sandbox (build machine, 10 processors, max-jobs 8, rustc 1.100.0): cargo 45 s, peak rustc RSS 1.66 GB (the rouge_compositor crate itself). Key check: bst show of rouge/compositor.bst and oci/test/stack.bst gave the same keys (3af7d3fb..., b55f7a42...) before and after editing an unrelated file under os/docs and one under kit/; the element's key depends only on its two pinned refs, its dependencies and its commands. Pushed base/compositor-element at 90684742; base run 50437985911.
- 2026-12-19T03:46Z A wait that is not this task's: the base system's coordinator reports that until about 05:30 UTC every arm64 image job of the base workflow takes 85 to 115 minutes instead of 7 (main's arm64 cache entry for the unserved freedesktop-sdk elements was pruned by mistake; fixed on main, the entry is being rebuilt). The run on base/compositor-element is left to finish, not cancelled; x86_64 jobs are read meanwhile; the branch merges main before its next push.
- 2026-12-19T03:46Z Waiting on the shared cache, not on this work: run 50437985911's arm64 image job rebuilds freedesktop-sdk's unserved elements because main's arm64 cache entry was pruned (fixed on main in d8c149f1); the arm64 job takes 85 to 115 min until it is rebuilt. Not cancelled; the wait's end moved to two hours from the run's start; reading the x86_64 jobs meanwhile. Next push merges origin/main first.
- 2026-12-19T03:56Z x86_64 image job of run 50437985911 green in 22.5 min: rouge/compositor.bst fetched in 20 s (repository 3 s, cargo vendor 4 s) and built in 2 min 27 s on a 4-processor runner (cargo 2 min 19 s); the step that builds the images took 12.5 min, of which the images themselves (oci/image, oci/test/image, oci/nvidia/image, about 2.5 min each, never cached) and the compositor are most. aarch64 image job still rebuilding freedesktop-sdk's pruned entry.
- 2026-12-19T05:35Z Two hours from the start of run 50437985911 (05:34 UTC): every x86_64 job is green (image, lint, accounts, updates, integrity, graphics among them); the aarch64 image job's Build step has run since 03:34:58 (2 h), still rebuilding freedesktop-sdk's arm64 artifacts after the pruned cache entry; its limit is 300 min. Question to the coordinator: keep waiting (I go on until 06:35 UTC, then ask again), or prove the element's binary in the VM from another source? Not cancelled.
