---
id: T078
title: A remote machine for kit's builds and checks
status: in-progress
owner: infrastructure agent
area: kit
created: 2026-12-17
updated: 2026-12-17T21:44Z
---

## Goal

The owner has provided a second machine, reached with their remote tool, for remote builds (2026-12-17: not the full Linux build machine yet, but it should already help). Agents and the coordinator can run kit's builds and targeted checks there instead of on the owner's laptop, with one command, and a run there keeps going when the laptop sleeps.

## Done when

- [ ] A Linux environment on the remote machine that matches the workflow's container, with the toolchain inside it and nothing installed on the machine itself.
- [ ] One command runs a given branch's build or checks there and returns the output and exit status; a run survives the laptop sleeping and its result can be read afterwards.
- [ ] Measured: a cold and a warm build and one suite, against the laptop's build machine.
- [ ] Written down for agents (how to use it, its limits) with no machine names or paths in tracked files.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T21:28Z started
- 2026-12-17T21:37Z Machine probed: Apple Silicon, 18 cores, 36 GB; OrbStack's Linux VM is capped at 16 GB (its own setting, left alone); a UTM VM of about 16-17 GB has run there for 50 days, so memory is the limit (37% free with both up). Free disk 80 GB at 13:25. The Fedora image set up with kit/tests/ci/setup-fedora.sh --rust in 46 s (dnf 60 s on a first try), 3.4 GB. Coordinator: footprint within 30 GB, one target folder, df check before large steps. Design changed accordingly: one worktree and one target folder for all branches, one kit job at a time.
- 2026-12-17T21:37Z The machine is kit only for now, by the owner, 2026-12-17 (the base-OS work does not build there): sizing to the machine itself, starting from three kit jobs at once, one compile of the renderer's main crate at a time, within the 30 GB disk budget and the 15 GB free floor. Design: three slots, each a worktree with its own target folder (a new slot's target cloned copy-on-write from another's).
- 2026-12-17T21:44Z kit/tests/tools/remote works end to end (branch kit/t078). Measured on the machine, 6 cargo jobs: the native module cold (empty target, cargo home empty) 2m23s, largest process 5.9 GB, container peak 7.2 GB, target 1.7 GB, cargo home 0.8 GB; warm after touching kit-core 31 s. Hosted arm64 runner: 6m16s cold.
