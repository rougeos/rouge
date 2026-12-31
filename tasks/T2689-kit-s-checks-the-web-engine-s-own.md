---
id: T2689
title: Kit's checks: the web engine's own program is compiled
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:52Z
---

## Goal

On 2026-12-29 a change of the framework (T2636) left the web engine's own program uncompilable, and it was seen only when an image was built. No check of ours compiles that program: it was left out because it downloads the engine and compiles a large library first (330 s).

A run that touches what the program is made of should say so before it lands, without making the other runs slower.

## Done when

- [x] A kit run that changes a crate the engine's program uses compiles it, on both processors, and is red where it does not compile
- [x] A run that touches none of them does not start it, and no other job waits for it
- [x] Seen red with the two lines of T2636 put back
- [x] The time and the cache it costs are measured and written in kit/docs/ci.md

## Log

- 2026-12-30T02:21Z started
- 2026-12-30T02:24Z Found the cost: cef-dll-sys's build script (download, C++ wrapper, TLS library in its build dependencies) is not needed for a check: overriding its links key drops all of it. clippy of kit-web-cef takes 8 to 20 s on the Mac with no engine, mac.rs included. Committed job 'web engine' (both processors), a macOS step, and a list check against rustc's dep-info (it caught kit/design/theme.css).
- 2026-12-30T02:44Z Run 52662602170 (091edc7f98): web engine green on arm64 (job 50 s) and x86_64 (60 s), the macOS step green (16 s); unit-first with the planner tests green. Pushed a throwaway commit with T2636's two lines back to see it red.
- 2026-12-30T02:46Z Red as wanted: run 52665244533 (2be7fd30e6, T2636's lines back), web engine arm64 and x86_64 failed with E0063 at view.rs:165 and :247 in ci status. Throwaway reverted, rest of the run cancelled. Not started elsewhere: planner tests (plan_test Engine). Cost: 50/60 s a job, mac step 16 s, no cache. The check is ready for the coordinator.
- 2026-12-30T02:46Z checked: A kit run that changes a crate the engine's program uses compiles it, on both processors, and is red where it does not compile
- 2026-12-30T02:46Z checked: A run that touches none of them does not start it, and no other job waits for it
- 2026-12-30T02:46Z checked: Seen red with the two lines of T2636 put back
- 2026-12-30T02:46Z checked: The time and the cache it costs are measured and written in kit/docs/ci.md
- 2026-12-30T02:47Z Apps' measurement (engine's program built in every hosted trial, 316 s arm64, 121 s x86_64): my job cannot leave the program, it never links. Not built; what it would take:
  - 1. One key: T2691's `dev/web-engine key` plus theme.css and .cargo (proposed in T2691's log); it is not on main yet.
  - 2. A producer: a kit.yml job that builds kit-web-engine --release in the Fedora box (engine fetched by fetch.sh; cmake, ninja and the libraries of an untracked trial script) when no artifact kit-web-engine-linux-<arch>-<box tag>-<key> exists, and uploads program + SHA256SUMS. Artifact only, no Actions cache.
  - 3. A taker: a step in kit-job.yml that finds the artifact by name among kit.yml runs of this repository only (a name alone says nothing of who made it), downloads with os/tools/ci-get-artifact, checks the digest and places it; nothing found, the command builds as now.
  - The engine's distribution is still fetched by the taker (checksum pinned). Runner cost: one such build per new key and processor. A piece of its own: two workflows, a script shared with an unlanded branch, and its own trials.
- 2026-12-30T02:47Z Read by the coordinator at 5efde79d04: accepted, it goes into the 79th build.
  - It costs 50 to 60 s beside the other jobs, with no download of the engine and no cache.
  - The built program as an artifact stays a later step, once T2691's script for its key is on main.
- 2026-12-30T06:52Z On main with the 79th build (1aee2b5fa9).
- 2026-12-30T06:52Z done
