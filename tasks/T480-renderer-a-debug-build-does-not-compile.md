---
id: T480
title: Renderer: a debug build does not compile since the port (two fields missing in the verify code)
status: done
owner: t317-spell
area: kit
created: 2026-12-22
updated: 2026-12-22T17:48Z
---

## Goal

A debug build of the framework does not compile, on main since the renderer was moved forward on 2026-12-22 (found by the autocorrect agent while merging main, T343).

The renderer's own verify code, which is compiled only with debug assertions, destructures a struct without two fields that one of our fork's commits added (a soft clip's inset and bands). Release builds, which CI, the image and the Mac's canvas all use, are not affected, which is why nothing went red.

Measured by the agent on the remote machine: a debug check of the native module fails on main's pin and passes on the pin before the port; in the fork, the commit that added the fields fails and its parent passes.

Who it hurts: anyone who compiles the framework without the release profile, and any check we add that does.

## Done when

- [x] The fix as a patch for the fork under kit/patches/rune/proposed/, with its note: the two fields named in the verify code's pattern and compared as its other fields are (not skipped with ..), and a debug check of the renderer's crate passing with it on the remote machine.
- [x] A guard so that it cannot come back unseen: the cheapest step that compiles the verify code (a debug check of the one crate, or of the native module), in the kit workflow, with its measured time; if it costs more than about two minutes, say so before adding it.
- [x] Pushed to the fork by the coordinator on top of its head, tagged; main's pin moved to it by a branch whose full run is read. It goes after the held input (T444) has landed, since the fork's head already holds that commit.

## Log

- 2026-12-22T13:25Z started
- 2026-12-22T13:28Z The fix, as a patch for the fork: kit/patches/rune/proposed/verify-clip-inset-bands.patch, on branch kit/t480-debug-verify (4fc1ff86).
  - clip_inset and clip_bands named in diff_visual_rare_extra's pattern and compared with cmp_opt_eq, as clip_corners is (both are Option of PartialEq and Debug types).
  - Applies to the fork's head af8e03d0 (git apply --check). The two files involved are the same at main's pin cb0f6aa1.
  - Noted under the clipping patch in kit/patches/rune/README.md.
  - Debug checks and the guard's timings started on the remote machine.
- 2026-12-22T13:32Z The patch proven on the remote machine (run 20261222-132845-9f88; 18 processors, 6 cargo jobs):
  - At the fork's head af8e03d0 without it: cargo check -p rune-el (debug) fails, E0027 at visuals.rs:131, in 8 s cold.
  - With it: Finished, 3 s.
  - Kit's workspace, the renderer at main's pin cb0f6aa1 with the patch (as a [patch] section): debug check -p rune-el 7 s cold, then -p kit-node-host 23 s more; -p kit-node-host alone, cold, 27 s. Peak memory 3.3 GB.
  - The guard proposed, on the branch (f8588501): a job 'debug check (arm64)' beside the build, needing no other job, that starts the container and runs cargo check --locked -p kit-node-host in the dev profile.
  - The whole native module rather than rune-el alone: 20 s more on the remote machine, and it also covers debug-only code in our own crates and the other renderer crates.
  - On main always; on a branch when what the macOS job is compiled from changed, or [debug] in the head commit.
  - Its first run must fail at main's pin, which still has the bug: that is the guard seen to fail. It goes green when the pin moves to the fork's commit.
  - Its time on the runner is being measured on the branch's run.
- 2026-12-22T13:36Z The fix is on the fork: commit f3f5be97, tag pin-2026-12-22k, pushed by the coordinator on top of the fork's head (the agent's patch, four lines, read; proven by the agent with a debug check on the remote machine, failing without and passing with). Main's pin moves to it after the held input (T444) has landed, since k contains that commit. The guard job is on the branch, its first run expected to fail at main's pin.
- 2026-12-22T13:37Z The coordinator pushed the patch to the fork as f3f5be97 (tag pin-2026-12-22k), on af8e03d0. The branch's pin moves to it only after T444 lands, since k also holds the held-input commit.
- 2026-12-22T13:43Z Waiting on runners: run 51070372088 (f8588501) pushed 13:32Z, its plan job still queued at 13:46Z. Not my own work; I read it again every few minutes.
- 2026-12-22T13:49Z The guard's step timed as the job runs it, on the remote machine while the runners are stalled (run 20261222-134649-aa3c):
  - At main's pin, with an empty cargo home and target and 4 cargo jobs (an arm64 runner has 4 processors): cargo check --locked -p kit-node-host fails in 44 s, fetch included, with the line: error[E0027]: pattern does not mention fields clip_inset, clip_bands, at crates/rune-el/src/memo/verify/diff/visuals.rs:131:9.
  - The runner's time is still to be measured: run 51070372088 has been queued since 13:32Z (the organization's runners, T492).
- 2026-12-22T15:00Z The guard seen to fail on the runner, at main's pin: 'debug check (arm64)' in run 51070372088 failed in 1m27s, the check itself 43 s.
  - Its line: error[E0027]: pattern does not mention fields clip_inset, clip_bands, at crates/rune-el/src/memo/verify/diff/visuals.rs:131:9.
  - Under the two minutes. It runs beside the build, so it adds nothing to the time to a verdict; about 1.5 runner-minutes a run.
- 2026-12-22T15:01Z The guard failed on a runner at main's pin, as it must: job 'debug check (arm64)' of run 51070372088, 1m27s for the job and 43 s for its check stage, with the line error[E0027] 'pattern does not mention fields clip_inset, clip_bands' in the renderer's verify code. It runs beside the build, so it adds nothing before a verdict.
  - The coordinator cancelled the rest of that run at 15:03Z: its remaining arm64 jobs would have checked nothing this branch changes, and each takes a turn from a landing under today's runner cap (T492). The branch gets its full run when its pin moves to the fixed renderer, after T444 lands.
- 2026-12-22T16:41Z The coordinator: this no longer waits on the held input (T444). Main's renderer pin moved to pin-2026-12-22l with the scroll landing (61ff9802), and that pin holds this task's fix (f3f5be97). What is left is the guard: the branch merges main, the debug check passes at the merged head on the remote machine, then one workflow run.
- 2026-12-22T16:41Z Main's renderer pin moved to pin-2026-12-22l (0642cfaf) with the scroll landing, and it holds the fix (f3f5be97). Merging main into the branch now; then the guard once on the remote machine at the merged head.
- 2026-12-22T16:46Z Merged main twice (the pin 0642cfaf, then the remote tool of T540); head 8da98f9b, pushed [skip ci].
  - The patch is out of proposed/: kit/patches/rune/verify-clip-inset-bands.patch, noted as the fork's f3f5be97 (pin-2026-12-22k), in the pin since 0642cfaf, with its row in the table of checks.
  - The guard's debug check at the merged head is waiting for a slot on the remote machine (run 20261222-164200-8a7d, since 16:42Z).
- 2026-12-22T16:50Z Waiting on the remote machine, not my own work: run 20261222-164200-8a7d has waited since 16:42Z, with both slots busy and three runs queued before it (at 16:52Z).
- 2026-12-22T17:04Z The guard passes at the merged head 8da98f9b (pin 0642cfaf) on the remote machine (run 20261222-170143-d53f, as a proof on the coordinator's word, after the old tool's run was stopped):
  - cargo check --locked -p kit-node-host, dev profile, empty cargo home and target, 4 cargo jobs: exit 0, Finished in 48 s. Peak memory 2.7 GB.
- 2026-12-22T17:05Z The guard passes on the remote machine at the head merged with main (8da98f9b, pin 0642cfaf): the dev-profile check of the native module finishes in 48 s. The coordinator read the workflow's change (one arm64 job, no cache), told the OS coordinator, and gave the go for the one run.
- 2026-12-22T17:06Z Main merged again (8197b0d9 and after). The one workflow run, on the coordinator's go: head 12efb89a with [debug], run 51118089540.
- 2026-12-22T17:17Z The guard green on the runner: 'debug check (arm64)' in run 51118089540 (head 12efb89a, pin 0642cfaf) passed in 2m17s.
  - Its line: Finished dev profile [unoptimized + debuginfo] target(s) in 1m 25s.
  - That is slightly over the two minutes, because the earlier 1m27s was a run that stopped at the error; a full check costs 85 s. It runs beside the build, so it adds no time to a verdict: about 2.3 runner-minutes a run.
  - kit/docs/ci.md corrected with these times (bf2957ad, [skip ci]).
- 2026-12-22T17:47Z Run 51118089540 (head 12efb89a) passed whole. Every job succeeded on arm64, macOS and x86_64, with the debug check at 2m17s. Only box image was skipped, as it is when a prepared image exists. Head to land: bf2957ad (one Markdown commit on top, [skip ci]).
- 2026-12-22T17:48Z checked: The fix as a patch for the fork under kit/patches/rune/proposed/, with its note: the two fields named in the verify code's pattern and compared as its other fields are (not skipped with ..), and a debug check of the renderer's crate passing with it on the remote machine.
- 2026-12-22T17:48Z checked: A guard so that it cannot come back unseen: the cheapest step that compiles the verify code (a debug check of the one crate, or of the native module), in the kit workflow, with its measured time; if it costs more than about two minutes, say so before adding it.
- 2026-12-22T17:48Z checked: Pushed to the fork by the coordinator on top of its head, tagged; main's pin moved to it by a branch whose full run is read. It goes after the held input (T444) has landed, since the fork's head already holds that commit.
- 2026-12-22T17:48Z done

## Result

A debug build of the framework compiles again, and a job of the kit workflow checks it on every run of main.

The fix is in the renderer's pin since 0642cfaf. The guard landed as 46e3a8d4: the job "debug check (arm64)" compiles the native module without the release profile, beside the build, so it adds no time to a verdict.

Read by the coordinator on run 51118089540 (every job green, 20 jobs): the check passed in 1m25s, 2m17s for the job. On the pin before the fix it failed, as it should (run 51070372088).
