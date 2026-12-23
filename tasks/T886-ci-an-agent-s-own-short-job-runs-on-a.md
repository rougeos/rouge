---
id: T886
title: CI: an agent's own short job runs on a hosted runner, as on the build machine
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T15:31Z
---

## Goal

An agent runs a short job of its own (a repeat, a fault put in on purpose, a measurement that does not need a quiet machine) on a hosted runner, with the same command it gives the build machine today, and many run at the same time.

Why: the build machine runs two jobs at once. On the night of 2026-12-23 its line held 13 to 17 jobs, and an agent waited 20 minutes to several hours for one. The hosted runners have run more than a hundred jobs at once.

What stays on the build machine: measurements on pinned processors that must be compared with each other, and what needs its warm folders.

## Done when

- [ ] Measured first: how long a job waits and runs on the build machine, by kind, from its own records of the last two days; and what share could run on a hosted runner
- [ ] A workflow started by hand runs a branch's command in the same container as the kit runs, with the native modules of that commit's build where one exists, and gives back its output, its exit code and the files it names
- [ ] One tool for both places: the same words start, list, read and stop a job on either, and it says which place it chose and why
- [ ] A job on a hosted runner that needs no native build answers within 5 minutes of its start, shown on three real jobs
- [ ] The rules for agents are written in agents/ci.md and kit/docs/remote.md: what goes where, and what may never be in a job's text, since it is public

## Log

- 2026-12-23T15:22Z Started: reading the rules, the build machine's tool, the kit workflow and its container scripts.
- 2026-12-23T15:27Z Measured, the build machine's own records of two days (2026-12-21 15:27Z to 2026-12-23 15:21Z): 1,514 runs, 1,329 of them started and ended. Minutes, wait then run, median / nine in ten; in brackets the runs made since 2026-12-23 00:00Z.
  - all: 1,329 runs, wait 0.0 / 15.0, run 1.1 / 7.2 (326 runs: wait 10.2 / 37.2, run 2.8 / 11.6; 164 of them waited 10 minutes or more)
  - pinned processors or a bench: 161 (12%), wait 4.1 / 21.8, run 3.1 / 14.7 (72: wait 6.1 / 42.5)
  - compiles the native module: 451 (33%), wait 1.6 / 26.7, run 2.4 / 7.8 (159: wait 13.4 / 42.8, run 3.4 / 9.0)
  - names the module's build but compiles nothing big: 132 (9%), wait 0.0 / 4.5, run 0.5 / 2.7 (20: wait 2.9 / 19.9)
  - compiles the compositor: 177 (13%), wait 0.0 / 11.4, run 0.9 / 18.1 (32: wait 4.5 / 29.1)
  - compiles a small helper or crate: 30 (2%), wait 1.9 / 28.3, run 0.3 / 4.1 (11: wait 23.6 / 31.8)
  - no compile: 378 (28%), wait 0.0 / 4.4, run 0.0 / 0.3 (32: wait 3.8 / 20.9)
  - Total: 108 hours waited for 62 hours run; since midnight 79 hours waited for 27 run.
  - Share that could go to a hosted runner: 88% of the runs are not pinned or a bench. 54% compile no native module, so they need nothing but the container. The other 33% build the module; they gain where a kit run of the same Rust has already built it.
  - Limits of these figures: the kind is read from the command's words (packed scripts opened) and the log. 'Compiles the native module' is counted by the container's peak memory, which includes the file cache, so it is an upper bound: 103 logs show the compile itself. The 15 runs waiting now are not in the waits.
  - Seen while reading: the machine has 13 GB free, under the 15 a run needs to start, so it refuses new runs now.
- 2026-12-23T15:31Z The workflow file is ready to be read: .github/workflows/kit-job.yml, commit 0ad1b3a0d on kit/t886-hosted-jobs, sent to the coordinator.
  - It runs on the branch it tries and never on main, uses no cache, and keeps one artifact.
  - Its step that finds the modules a kit run built from the same sources was tried in a scratch clone, 3 s: it finds them after a change in TypeScript and refuses them after a change in Rust.
  - Next: the tool.
