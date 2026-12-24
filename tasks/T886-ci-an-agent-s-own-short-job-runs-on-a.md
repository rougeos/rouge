---
id: T886
title: CI: an agent's own short job runs on a hosted runner, as on the build machine
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

An agent runs a short job of its own (a repeat, a fault put in on purpose, a measurement that does not need a quiet machine) on a hosted runner, with the same command it gives the build machine today, and many run at the same time.

Why: the build machine runs two jobs at once. On the night of 2026-12-23 its line held 13 to 17 jobs, and an agent waited 20 minutes to several hours for one. The hosted runners have run more than a hundred jobs at once.

What stays on the build machine: measurements on pinned processors that must be compared with each other, and what needs its warm folders.

## Done when

- [x] Measured first: how long a job waits and runs on the build machine, by kind, from its own records of the last two days; and what share could run on a hosted runner
- [x] A workflow started by hand runs a branch's command in the same container as the kit runs, with the native modules of that commit's build where one exists, and gives back its output, its exit code and the files it names
- [x] One tool for both places: the same words start, list, read and stop a job on either, and it says which place it chose and why
- [x] A job on a hosted runner that needs no native build answers within 5 minutes of its start, shown on three real jobs
- [x] The rules for agents are written in agents/ci.md and kit/docs/remote.md: what goes where, and what may never be in a job's text, since it is public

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
- 2026-12-23T15:37Z Proved with three hosted jobs started together (runs 51370442715, 51370442742, 51370442503): answers in hand 2 min 7 s after the command was typed.
  - Repeats of the style package's tests, five times: exit 0, 10 s of command, one file handed back.
  - A fault put into plural.ts: the test caught it, exit 1, the run is red on the branch.
  - The system helper compiled from nothing: exit 0, 32 s of command.
  - Preparation took 34 to 37 s in each.
  - The workflow is on main (5812a10af). The tool and a wider search for built modules are on the branch, f5e976bb1: with the search as landed 17 of the 60 newest branches find modules built from their sources, with the wider one 40.
- 2026-12-23T15:45Z checked: Measured first: how long a job waits and runs on the build machine, by kind, from its own records of the last two days; and what share could run on a hosted runner
- 2026-12-23T15:45Z checked: A workflow started by hand runs a branch's command in the same container as the kit runs, with the native modules of that commit's build where one exists, and gives back its output, its exit code and the files it names
- 2026-12-23T15:45Z checked: One tool for both places: the same words start, list, read and stop a job on either, and it says which place it chose and why
- 2026-12-23T15:45Z checked: A job on a hosted runner that needs no native build answers within 5 minutes of its start, shown on three real jobs
- 2026-12-23T15:45Z checked: The rules for agents are written in agents/ci.md and kit/docs/remote.md: what goes where, and what may never be in a job's text, since it is public
- 2026-12-23T15:45Z All five items hold; the tool, the wider search and the rules are on main (f5a462550). One commit of figures for kit/docs/remote.md is left on the branch.
  - Jobs of this task on hosted runners, preparation 31 to 41 s in each: a behaviour part under a session with built modules 40 s, exit 0; x86_64 exit 0; the native module compiled again after a change in Rust 183 s, 3 and a half minutes in all; one stopped by hand, its output so far kept.
  - The tool has a test of its hosted side (6 checks in the unit job); eight faults put into the tool were each caught, on a hosted runner.
  - In use: ten jobs of other agents within a minute of the message, nine running at once, each started within about 8 s.
  - Not verified: the new line in the unit job has run in hosted trials only, not yet in a kit run; no base system container exists yet, only its input.
- 2026-12-23T15:46Z Correction: seven different faults were put into the tool, not eight; one was put in twice, since its first form failed by a wrong name of mine.
- 2026-12-23T15:53Z The coordinator landed the workflow, the tool, its test and the rules (f5a462550). Ten jobs of other agents started within a minute of the message. A last commit follows: a command given as several words keeps its quotes, on both places.
- 2026-12-23T15:53Z A fault found in use by another agent: a command given as several words lost its quotes, on both places, so `bash -c SCRIPT` ran only the script's first word. In one hosted run a lone `set` printed the container's variables: its settings only, no token and nothing private, checked by the agent, the coordinator and here.
  - Now several words are refused with a line that says to give one quoted string. The case in the test fails on the tool as main had it and passes now (hosted run 51374120419).
  - Head 1b94e40592 of kit/t886-hosted-jobs sent for landing.
- 2026-12-23T16:32Z done

## Result

An agent's short job runs on a hosted runner, about two minutes from the typed command to its first line. On main, with the rules in kit/docs/remote.md.
