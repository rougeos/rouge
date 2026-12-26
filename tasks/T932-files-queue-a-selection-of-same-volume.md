---
id: T932
title: Files — Queue a selection of same-volume moves together
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T797
---

## Goal

A successful move changes both folders and can invalidate the next selected row. Check the rows together before the first rename. Keep the result of each job separate once work begins.

Use the existing T846 rename checks. Respect any operation that committed before cancellation. Leave folder moves, cross-volume removal and the T797 design round unchanged.

## Done when

- [x] Reproduce a fast rename changing the displayed folders while other selected files are still being checked. Measure how many jobs reach the queue with independent starts and with one selection.
- [x] Reuse the T930 admission path for regular files. Reject an invalid selection before dispatch. Verify the original source and both parent folders for each attempt, cancellation, Quit, byte names and a conflict without overwriting.
- [ ] Exercise actual same-volume renames on both Linux targets and inspect the resulting files before landing. Keep the existing refusal for a different volume and never copy then delete.

## Log

- 2026-12-23T17:16Z started
- 2026-12-23T17:17Z Starting from reviewed 6df865746. Measuring independent starts on generated Home folders with real Linux no-replace renames, controlled identity replies and the actual Files queue.
  - The trial uses an isolated in-memory filesystem and a disposable test adapter under build. The Kit native job remains a separate check.
- 2026-12-23T17:18Z Before editing, fast independent starts moved 1 of 256 files serially and 2 of 256 with all later identity replies withheld until the first rename. Holding the first producers allowed 256.
  - The destination and source cache counts matched the generated files. Reusing the T930 preparation with its existing per-job producer checks.
- 2026-12-23T17:19Z With one shared selection, all 256 moves were queued before the first rename, held or fast. The 11 measured rounds had a peak of two active jobs.
  - Fast admission took a median 1.43 ms versus 27.86 ms with all independent replies ready. The selection needed two identity lookups and four directory opens versus 512 and 1,024. The timing is from controlled Linux aarch64 runs.
- 2026-12-23T17:19Z checked: Reproduce a fast rename changing the displayed folders while other selected files are still being checked. Measure how many jobs reach the queue with independent starts and with one selection.
- 2026-12-23T17:21Z Added selection coverage to the existing producer suite, including a Linux native case with a raw byte name, its literal spelling and an occupied destination.
  - On Linux aarch64 the first focused run passed 118 checks and skipped nine needing the Kit module. Replaced parent and item checks, conflict, otherVolume, cancellation and Quit passed. Checking the on-disk identities separately.
- 2026-12-23T17:22Z The final two-file patch passed Files TypeScript and whitespace checks, 118 Linux arm64 checks (nine native skips) and 79 macOS controls (48 skips).
  - The new move test also passed separately against the disposable no-replace rename adapter with controlled identities. The byte name kept its device and inode, both moved names vanished from the source, both sides of the conflict retained their contents, and both listings refreshed.
  - The actual Kit module remains to be verified on both targets.
- 2026-12-23T17:22Z checked: Reuse the T930 admission path for regular files. Reject an invalid selection before dispatch. Verify the original source and both parent folders for each attempt, cancellation, Quit, byte names and a conflict without overwriting.
- 2026-12-23T17:22Z Signed 8449b9501835ba4462f25a252c48fd3aaa59918e on kit/t932-files-move-selection after review. The committed two-file diff matches the reviewed patch byte for byte, and strict TypeScript 7.0.2 checked folderCache.ts.
  - Replay confirmed 1 of 256 moves serially, 2 with delayed replies and all 256 in one selection. Median admission was 2.82 ms for the selection and 45.59 ms for concurrent independent starts. No workflow started.
- 2026-12-23T17:23Z blocked: Waiting for Kit native Files producer checks on both Linux targets, aarch64 and x86_64.
- 2026-12-23T17:23Z Verified the signed two-file change 8449b9501 against the reviewed patch. The source, destination and selected row checks are shared with copies. Sent to Kit for the next joint run after T930.
- 2026-12-23T17:34Z Kit accepted 8449b9501 for the next shared build after T930.
- 2026-12-23T17:47Z blocked: Verified the reviewed patch in Kit run 51398035679 at d6579deaa. Waiting for arm64 and x86_64 results by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. A committed rename survived cancellation and Quit independently of the remaining moves.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z Kit landed 5e2c9e06e. Compared every file in apps/ at ccb7327f2 on main against d6579deaa from run 51398035679. The trees match. Still checking x86_64.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

Same-volume moves retain committed renames through Cancel and Quit. The cross-volume refusal never started a copy. Landed at 5e2c9e06e.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
