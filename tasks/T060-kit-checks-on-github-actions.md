---
id: T060
title: Kit checks on GitHub Actions, asynchronously
status: done
owner: ci agent
area: kit
created: 2026-12-17
updated: 2026-12-17T07:36Z
---

## Goal

The owner (2026-12-16, D79):
- the framework's full checks run on GitHub Actions on standard runners, "so that we're never blocked on them";
- "there are ways to free up A LOT of space on github runners. Look at our Davinci Resolve flatpak for inspiration."

A workflow that runs for every kit work branch and for main: build, unit tests, behaviour on drawn frames, pictures, conformance, in parallel jobs, with the results and pictures as artifacts and a summary an agent can read with gh.

Measured cause of the move: one compile of the renderer's main crate takes about 14 GB.

## Done when

- [x] A workflow file for kit that runs on pushes to kit work branches and to main (kit paths), without starting or cancelling any of the OS workflows.
- [x] The full suites pass on a standard runner (arm64 first; x86_64 as a second job), with the renderer's compile fitting (freed disk, swap, cache); timings written down.
- [x] Three runs of the same commit: every check that differs between runs is listed with its cause.
- [x] kit/docs/ci.md: how an agent pushes a branch, reads a run's result and its pictures, and what stays local.
- [x] Checked by the coordinator and on main; AGENTS.md updated by the coordinator.

## Log

- 2026-12-17T02:25Z started
- 2026-12-17T02:27Z Constraint from the OS coordinator (shared Actions cache, 10 GB, OS holds 8.9 GiB): no target/ or sccache in actions/cache; kit- prefix, a few hundred MB at most, saved from main only;
  - carry the compiled renderer as artifacts (within a run, and across runs keyed by pin, toolchain, arch); about five jobs per architecture;
  - check gh cache list before and after.
- 2026-12-17T02:29Z Read the suites and the coordinator machine's setup (Fedora 44 container, Node 26.15.0, sway 1.11).
  - The DaVinci Resolve Flatpak repository is not visible: the flatsoftware org shows 0 public repositories to gh; using os/tools/ci-prepare's approach (credited to ublue-os) instead.
  - Plan: Fedora 44 container on the runner; build job carries the addon, vinput and scroll_trace to four parallel test jobs as an artifact;
  - the compiled renderer (target/release and cargo's sources) carried across runs as an artifact keyed by pin, toolchain and arch.
- 2026-12-17T02:32Z Pushed kit/t060-ci (eb27694): first run 49960092360 started; only the kit workflow started (no OS workflow).
- 2026-12-17T02:33Z Run 49960092360: container setup (dnf, Node, Rust) took 42 s on arm64; the cold renderer build is running.
- 2026-12-17T02:46Z Actions cache before kit runs: 9.58 GB in 34 entries, none starting with kit-.
  - Run 1 failed at container start: Fedora's sway has the cap_sys_nice file capability, so the container needs --cap-add SYS_NICE (fixed). Run 49960408446 building.
- 2026-12-17T05:06Z The Mac was offline for about 2.5 hours; resumed.
  - Run 49960408446 (2 of the branch): container up (dnf 211 s this time against 38 s before, mirror speed; Rust toolchain 5 s), then failed because suite.sh was committed without its executable bit.
  - Fixed; added kit/tests/tools/ci (status, wait, pictures).
- 2026-12-17T05:23Z Run 49980954643 (3): cold build green on both arches. arm64 build job 11m39s (addon 6m16s, scroll_trace 3m35s because cargo rebuilds the renderer's crates under the example's features, vinput 9 s);
  - x86_64 14m12s. Renderer compile on the runner: largest process 5.5 GB, runner peak 7.0 GB, no swap used (not the 14 GB measured locally).
  - Renderer artifact 1.1 GB. unit passed on both. behaviour, pictures, conformance failed at once: Node needs libatomic (pulled in by gcc only in the build container). Fixed and pushed.
- 2026-12-17T05:41Z Run 49983226263 (4, warm): all ten jobs green on both architectures. arm64: build 5m56s (renderer artifact 1.1 GB, download 75 s, unpack 6 s; our crates only, 2m45s), unit 1m33s, pictures 3m08s, behaviour 7m01s, conformance 8m55s;
  - wall time about 15 minutes.
  - Counts arm64: components 248 PASS 3 KNOWN, tasks 90 PASS, conformance 157 PASS, snapshots 0 failed (67+8+8 entries per scale), restart 8, switches 8. Now the three runs of one commit.
- 2026-12-17T05:41Z checked: A workflow file for kit that runs on pushes to kit work branches and to main (kit paths), without starting or cancelling any of the OS workflows.
- 2026-12-17T06:01Z Noted the relaxed cache rule (D162: 50 GB, 60 jobs).
  - Not used for now: the renderer travels as a 1.1 GB artifact per architecture (download 75 s, unpack 6 s), nothing else needs caching (npm ci 4 s, the unit job's cargo 25 s).
  - A kit- cache could save at most the download's difference, under a minute per build; to measure as a second step if wanted.
- 2026-12-17T06:31Z Three runs of commit 29f4568 (49985732338 push, 49988032252 and 49990357184 dispatched): every check gave the same result in all three, on both architectures (behaviour 338 PASS and 3 KNOWN, conformance 157 PASS, restart and switches 16 PASS, snapshots 0 failed, unit green).
  - No unsteady check found. x86_64 is as green as arm64. Actions cache: no kit- entry saved (this workflow uses no actions/cache).
  - Artifacts per warm run about 120 MB; the renderer artifact 1.1 GB per architecture, made once per pin and toolchain. Pushed 9ace81c: kit/docs/ci.md and the ci tool's pictures fix.
- 2026-12-17T06:31Z checked: The full suites pass on a standard runner (arm64 first; x86_64 as a second job), with the renderer's compile fitting (freed disk, swap, cache); timings written down.
- 2026-12-17T06:31Z checked: Three runs of the same commit: every check that differs between runs is listed with its cause.
- 2026-12-17T06:31Z checked: kit/docs/ci.md: how an agent pushes a branch, reads a run's result and its pictures, and what stays local.
- 2026-12-17T06:46Z Head 9ace81c, run 49992642742: all ten jobs green (checked with kit/tests/tools/ci wait, exit 0). Finished on the agent's side; ready for the coordinator's check.
  - Not done: a kit- compile cache (not needed so far), the cause of the 5.5 GB vs about 14 GB difference in the renderer compile's memory.
- 2026-12-17T06:48Z coordinator: read the workflow and its scripts (read-only permissions, actions pinned by commit, its own concurrency group, no use of the Actions cache, a branch's renderer artifact never reaches main's runs).
  - The branch was 80 commits behind main, so its seven commits are stacked on today's main as branch kit/ci-on-main (b3be7f4), with the canvas's worker check added to the behaviour job;
  - that run is the coordinator's check (new renderer pin, so a cold build). It lands on main when that run is read, after telling the OS coordinator.
- 2026-12-17T07:15Z coordinator: first run on today's main (b3be7f4, run 49995057481):
  - arm64 all five jobs pass (behaviour 412+90+11 PASS, conformance 186 PASS, canvas.switch median 0.96 at a load of 0.48). x86_64:
  - pictures failed on window-layout.mjs not ending within 60 s, a real fault in the script (process.exit() now and then never returns; reproduced 4 in 40 on the build machine; fixed in three picture checks, 60 runs each clean);
  - behaviour failed on 8 template-list glide cases (T071, also seen locally). Second run pushed with the fix, the canvas.switch load rule (T073) and the summary's UNJUDGED column.
- 2026-12-17T07:36Z checked: Checked by the coordinator and on main; AGENTS.md updated by the coordinator.
- 2026-12-17T07:36Z done

## Result

On main since 2026-12-17: .github/workflows/kit.yml, kit/tests/ci/, kit/tests/tools/ci, kit/docs/ci.md; AGENTS.md and spec 13 say how agents use it.

Checked by the coordinator: read the workflow and scripts; two runs on today's main as branch kit/ci-on-main (49995057481, 49999111291).

Second run:
- build, unit, pictures and conformance pass on both architectures (conformance 186 PASS; canvas.switch median 0.83 and 1.09 frames);
- behaviour fails on both on list glide cases that sometimes do not start (T071, a fault in the product or its check, on main since T066, not in the workflow).

The first run found a picture check that now and then never exited; fixed.

Warm run about 15 minutes; cold build about 12.
