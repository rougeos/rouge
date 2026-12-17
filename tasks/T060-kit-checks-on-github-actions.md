---
id: T060
title: Kit checks on GitHub Actions, asynchronously
status: in-progress
owner: ci agent
area: kit
created: 2026-12-17
updated: 2026-12-17T02:32Z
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
- 2026-12-17T02:29Z Read the suites and the coordinator machine's setup (Fedora 44 container, Node 26.15.0, sway 1.11). The DaVinci Resolve Flatpak repository is not visible: the flatsoftware org shows 0 public repositories to gh; using os/tools/ci-prepare's approach (credited to ublue-os) instead. Plan: Fedora 44 container on the runner; build job carries the addon, vinput and scroll_trace to four parallel test jobs as an artifact; the compiled renderer (target/release and cargo's sources) carried across runs as an artifact keyed by pin, toolchain and arch.
- 2026-12-17T02:32Z Pushed kit/t060-ci (eb27694): first run 49960092360 started; only the kit workflow started (no OS workflow).
