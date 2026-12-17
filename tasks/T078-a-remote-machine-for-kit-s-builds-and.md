---
id: T078
title: A remote machine for kit's builds and checks
status: in-progress
owner: infrastructure agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:03Z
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
- 2026-12-17T21:49Z The owner raised the remote Linux VM's memory cap to 32 GB (2026-12-17); its restart killed my behaviour run 20261217-214414-77a4 midway (114 PASS so far, not a failure of the tool). 'wait' reported it lost and returned, as intended; a docker that does not answer now reads 'unknown' (keep waiting) instead of 'lost'. Rerunning. Host memory just after: 49% free, swap 9.2 of 10 GB used, 14 GB in the compressor (the other VM's pages).
- 2026-12-17T21:49Z coordinator: read on the machine after the owner raised the Linux VM's memory cap (2026-12-17): 32 GB, 18 CPUs, 71 GB of disk free, host memory 48% free. The owner confirms the other virtual machine there is the macOS test VM, so it stays up and the two share the host: kit's containers are sized for the host with that VM running.
- 2026-12-17T21:52Z Laptop's build machine (rouge-de-ts, through build/locks/heavy, HEAVY_NO_CACHE=1, 3 cargo jobs, nice, a fresh target folder, crates already downloaded): native module cold 5m14s, largest process 5.35 GB. Remote: 2m23s cold with downloads, 6 jobs.
- 2026-12-17T22:03Z Remote behaviour suite (remote suite kit/t078 behaviour, run 20261217-214913-e724): passed, 539 PASS 0 FAIL; 13m52s from the laptop's side, 829 s in the container: build 55 s (warm), setup 3 s, components 671 s, tasks 58 s, worker 42 s; container memory peak 3.9 GB. Slower than the hosted runner (behaviour job 6m52s to 7m04s): to look into. The same suite on the laptop's build machine failed to start (sway segfaulted in tests/lib/session.sh on rouge-de-ts, 'session.seat' FAIL), so no laptop number for it from this run.
