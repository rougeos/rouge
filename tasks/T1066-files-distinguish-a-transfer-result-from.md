---
id: T1066
title: Files — Distinguish a transfer result from work that still needs a window
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T856
---

## Goal

Preserve access to a failed copy or move, or a move whose destination could not be confirmed, after closing the last browser. The current session reader only reports work that would hold Quit.

Give the presenter enough information to distinguish unfinished work from a result that can be dismissed. Keep the current design round, actual window integration and recovery after a restart separate.

## Done when

- [x] Report uncovered failures and moves with changed or unverified destinations. Preserve the priority of active work and conflicts. Ignore a result already in a separate visible window and a successful or canceled operation.
- [x] Cover rapid failure, browser close and reopen, separate views, a mix of active and terminal jobs, dismissal and explicit Quit. Keep the existing Quit and retry rules. No extra timer or second list of jobs.
- [x] Check the Files controller and queue against the signed T1056 change. Review combined Kit results on both Linux architectures before landing.

## Log

- 2026-12-23T21:44Z started: Implementing a single reason for the dedicated group on the signed T1056 queue, retaining the current host and retry rules.
- 2026-12-23T21:44Z Verified the T1056 parent signature at 2d0b6dd76. The initial 154 focused Files checks, types and structure passed on Linux arm64 with Kit fc1197de3 in the private copy. Only tests consume the old boolean.
- 2026-12-23T21:46Z The added rapid failure test first observed false with the original reader. It now reads result. The queue query reports work first and skips visible separate IDs. The initial 157 focused checks passed, including the mixed conflict, dismissal, and uncertain move cases.
- 2026-12-23T21:46Z checked: Report uncovered failures and moves with changed or unverified destinations. Preserve the priority of active work and conflicts. Ignore a result already in a separate visible window and a successful or canceled operation.
- 2026-12-23T21:46Z Final Linux arm64 run passed all 157 focused checks, scoped types and structure for 37 files. The Kit controlled host handled seven starts and three Quits. The actual reader passed the 30 generated T1064 comparisons.
  - Both versions made 18 native commits including eight after manual retry. Results held no Quit and no idle timer. Actual windows and result acknowledgment stay in T856 and T797.
  - Ready for review against 2d0b6dd76. The four-file diff has SHA-256 e6306ce1d88bbadc7c947f66a0e41bc3c6095fdf201b2be70134552a4714f564.
- 2026-12-23T21:46Z checked: Cover rapid failure, browser close and reopen, separate views, a mix of active and terminal jobs, dismissal and explicit Quit. Keep the existing Quit and retry rules. No extra timer or second list of jobs.
- 2026-12-23T21:46Z blocked: Waiting for Apps review before signing and combined Kit checks on both Linux targets.
- 2026-12-23T21:47Z started: Apps approved the exact four-file patch for local signing.
- 2026-12-23T21:47Z unblocked: Verified the approved patch, parent and tested sources before signing.
- 2026-12-23T21:47Z Signed 1782f7c7f11dd8435b79caf623c7445e45759f1f locally on parent 2d0b6dd76 with [skip ci]. Verified the SSH signature, exact approved patch, tested file hashes and clean worktree. No push.
- 2026-12-23T21:47Z blocked: Waiting for combined Kit and Files verification on Linux arm64 and x86_64 before landing.
- 2026-12-23T21:48Z Compared the four reviewed files at 1782f7c7f with 2d0b6dd76. Confirmed the signature and e6306ce1d88b diff and checked the 30 paired outcomes. No change in writes or Quit behavior. Sending for combined verification.
- 2026-12-23T22:01Z Kit included 1782f7c7f on top of T1056 at 00451779d. Verified all Files paths against a fresh merge with the chooser tests. Both architecture results remain outstanding.
- 2026-12-23T23:18Z On main in 6a15a42d3. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Check the Files controller and queue against the signed T1056 change. Review combined Kit results on both Linux architectures before landing.
- 2026-12-23T23:18Z done

## Result

Files distinguishes unfinished work from a result that needs attention. A committed move with uncertain destination status can be reviewed without retrying it or holding Quit. Native windows remain in T856.
