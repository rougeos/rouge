---
id: T078
title: A remote machine for kit's builds and checks
status: done
owner: infrastructure agent
area: kit
created: 2026-12-17
updated: 2026-12-17T23:47Z
---

## Goal

The owner has provided a second machine, reached with their remote tool, for remote builds (2026-12-17: not the full Linux build machine yet, but it should already help).

Agents and the coordinator can run kit's builds and targeted checks there instead of on the owner's laptop, with one command, and a run there keeps going when the laptop sleeps.

## Done when

- [x] A Linux environment on the remote machine that matches the workflow's container, with the toolchain inside it and nothing installed on the machine itself.
- [x] One command runs a given branch's build or checks there and returns the output and exit status; a run survives the laptop sleeping and its result can be read afterwards.
- [x] Measured: a cold and a warm build and one suite, against the laptop's build machine.
- [x] Written down for agents (how to use it, its limits) with no machine names or paths in tracked files.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T21:28Z started
- 2026-12-17T21:37Z Machine probed: Apple Silicon, 18 cores, 36 GB; OrbStack's Linux VM is capped at 16 GB (its own setting, left alone);
  - a UTM VM of about 16-17 GB has run there for 50 days, so memory is the limit (37% free with both up). Free disk 80 GB at 13:25.
  - The Fedora image set up with kit/tests/ci/setup-fedora.sh --rust in 46 s (dnf 60 s on a first try), 3.4 GB. Coordinator: footprint within 30 GB, one target folder, df check before large steps.
  - Design changed accordingly: one worktree and one target folder for all branches, one kit job at a time.
- 2026-12-17T21:37Z The machine is kit only for now, by the owner, 2026-12-17 (the base-OS work does not build there): sizing to the machine itself, starting from three kit jobs at once, one compile of the renderer's main crate at a time, within the 30 GB disk budget and the 15 GB free floor.
  - Design: three slots, each a worktree with its own target folder (a new slot's target cloned copy-on-write from another's).
- 2026-12-17T21:44Z kit/tests/tools/remote works end to end (branch kit/t078).
  - Measured on the machine, 6 cargo jobs: the native module cold (empty target, cargo home empty) 2m23s, largest process 5.9 GB, container peak 7.2 GB, target 1.7 GB, cargo home 0.8 GB;
  - warm after touching kit-core 31 s. Hosted arm64 runner: 6m16s cold.
- 2026-12-17T21:49Z The owner raised the remote Linux VM's memory cap to 32 GB (2026-12-17);
  - its restart killed my behaviour run 20261217-214414-77a4 midway (114 PASS so far, not a failure of the tool). 'wait' reported it lost and returned, as intended;
  - a docker that does not answer now reads 'unknown' (keep waiting) instead of 'lost'. Rerunning. Host memory just after: 49% free, swap 9.2 of 10 GB used, 14 GB in the compressor (the other VM's pages).
- 2026-12-17T21:49Z coordinator: read on the machine after the owner raised the Linux VM's memory cap (2026-12-17): 32 GB, 18 CPUs, 71 GB of disk free, host memory 48% free.
  - The owner confirms the other virtual machine there is the macOS test VM, so it stays up and the two share the host: kit's containers are sized for the host with that VM running.
- 2026-12-17T21:52Z Laptop's build machine (rouge-de-ts, through build/locks/heavy, HEAVY_NO_CACHE=1, 3 cargo jobs, nice, a fresh target folder, crates already downloaded): native module cold 5m14s, largest process 5.35 GB.
  - Remote: 2m23s cold with downloads, 6 jobs.
- 2026-12-17T22:03Z Remote behaviour suite (remote suite kit/t078 behaviour, run 20261217-214913-e724): passed, 539 PASS 0 FAIL;
  - 13m52s from the laptop's side, 829 s in the container: build 55 s (warm), setup 3 s, components 671 s, tasks 58 s, worker 42 s; container memory peak 3.9 GB.
  - Slower than the hosted runner (behaviour job 6m52s to 7m04s): to look into.
  - The same suite on the laptop's build machine failed to start (sway segfaulted in tests/lib/session.sh on rouge-de-ts, 'session.seat' FAIL), so no laptop number for it from this run.
- 2026-12-17T22:27Z Heaviest case measured (3 runs at once: a cold renderer compile + two behaviour suites, VM cap 32 GB, the macOS test VM up): host memory free never under 34% (48% idle), macOS swap 6.5 -> 7.8 GB, compressor 14 -> 19 GB, free RAM about 150 MB throughout.
  - Compile 136 s, peak 7.45 GB in its container; each behaviour run components 675/676 s, the same as alone (671 s), so the suites are bound by waiting, not CPU; LP_NUM_THREADS=4 made no difference.
  - Settled: 2 slots of 6.5 GB (sum 13 GB = what the host has free idle, 17 GB, less 4), 6 cargo jobs, one compile of the renderer's main crate at a time;
  - cold compile within 6.5 GB passes (110 s, no OOM kill). If the macOS test VM were stopped: 3 slots of 7 GB.
  - Hosted arm64 behaviour job on the same commit: 15m08s (run 50165850703, all green), against 13m49s remote (829 s in the container incl. a warm build).
- 2026-12-17T22:27Z End to end from the worktree: 'remote suite kit/t078 unit' passed (run 20261217-222547-ace5: build 1 s warm, setup 3, typecheck 0, cargo-test 8, npm-test 2 (29 pass), Cargo.lock unchanged; 14 s in the container, 17 s from the laptop). start/status/wait/log cycle (run 20261217-222611-fda0):
  - a caller of 'wait' killed after 20 s left the run going;
  - a later 'wait' streamed it and exited 7 with its FAIL line; 'status' 4 while running, 1 after.
  - Footprint on the machine: image 3.4 GB (toolchain inside), cargo home 0.76 GB, npm cache 38 MB, runs 0.5 MB, two slot worktrees 3.2 + 2.4 GB (targets 3.0 + 2.3 GB, partly shared as clones; node_modules 174 MB each);
  - about 10 GB in all. Free disk 167 GB after the owner's clean-up. Laptop's sway segfault on rouge-de-ts noted, not pursued.
- 2026-12-17T22:28Z checked: A Linux environment on the remote machine that matches the workflow's container, with the toolchain inside it and nothing installed on the machine itself.
- 2026-12-17T22:28Z checked: One command runs a given branch's build or checks there and returns the output and exit status; a run survives the laptop sleeping and its result can be read afterwards.
- 2026-12-17T22:28Z checked: Written down for agents (how to use it, its limits) with no machine names or paths in tracked files.
- 2026-12-17T22:28Z Laptop's build machine: its sway session does not start now (tests/lib/session.sh: sway segfault, then session.seat FAIL; retried once at 22:30Z, same), so the behaviour suite has no laptop number;
  - the warm build there (native module and vinput, through the lock with its compile cache) took 219 s against 55 s remote. 'Measured' left unticked for the coordinator to judge.
  - Done on my side; report sent.
- 2026-12-17T23:47Z checked: A Linux environment on the remote machine that matches the workflow's container, with the toolchain inside it and nothing installed on the machine itself.
- 2026-12-17T23:47Z checked: One command runs a given branch's build or checks there and returns the output and exit status; a run survives the laptop sleeping and its result can be read afterwards.
- 2026-12-17T23:47Z checked: Measured: a cold and a warm build and one suite, against the laptop's build machine.
- 2026-12-17T23:47Z checked: Written down for agents (how to use it, its limits) with no machine names or paths in tracked files.
- 2026-12-17T23:47Z checked: Checked by the coordinator and on main.
- 2026-12-17T23:47Z done

## Result

On main since 2026-12-17 (e7832dc), landed on run 50180392011, read by the coordinator: all ten jobs green on arm64 and x86_64, 189 conformance and 570 behaviour checks pass on each, one known difference (T098).

On the Mac the native module rebuilt at the new pin in 136 s and the canvas reopened from main with 125 entries from 27 files and no errors.

The remote build tool is kit/tests/tools/remote (kit/docs/remote.md):
- a branch's build or suite runs in the workflow's container on the remote machine and its result is read back;
- measured there, the native module builds cold in 2m23s (the laptop's build machine 5m14s, a hosted runner 6m16s) and warm in 31 s, the behaviour suite takes 13m49s;
- tried by the coordinator from a clean checkout (the unit suite of a branch, 12 s end to end).
