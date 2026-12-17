---
id: T060
title: Kit checks on GitHub Actions, asynchronously
status: in-progress
owner: ci agent
area: kit
created: 2026-12-17
updated: 2026-12-17T02:27Z
---

## Goal

The owner (2026-12-16, D79): the framework's full checks run on GitHub Actions on standard runners, "so that we're never blocked on them"; "there are ways to free up A LOT of space on github runners. Look at our Davinci Resolve flatpak for inspiration." A workflow that runs for every kit work branch and for main: build, unit tests, behaviour on drawn frames, pictures, conformance, in parallel jobs, with the results and pictures as artifacts and a summary an agent can read with gh. Measured cause of the move: one compile of the renderer's main crate takes about 14 GB.

## Done when

- [ ] A workflow file for kit that runs on pushes to kit work branches and to main (kit paths), without starting or cancelling any of the OS workflows.
- [ ] The full suites pass on a standard runner (arm64 first; x86_64 as a second job), with the renderer's compile fitting (freed disk, swap, cache); timings written down.
- [ ] Three runs of the same commit: every check that differs between runs is listed with its cause.
- [ ] kit/docs/ci.md: how an agent pushes a branch, reads a run's result and its pictures, and what stays local.
- [ ] Checked by the coordinator and on main; AGENTS.md updated by the coordinator.

## Log

- 2026-12-17T02:25Z started
- 2026-12-17T02:27Z Constraint from the OS coordinator (shared Actions cache, 10 GB, OS holds 8.9 GiB): no target/ or sccache in actions/cache; kit- prefix, a few hundred MB at most, saved from main only; carry the compiled renderer as artifacts (within a run, and across runs keyed by pin, toolchain, arch); about five jobs per architecture; check gh cache list before and after.
