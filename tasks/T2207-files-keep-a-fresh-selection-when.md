---
id: T2207
title: Files — Keep a fresh selection when another window releases earlier holds
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:49Z
parent: T2031
---

## Goal

In T2206 a delayed release across the volume could discard a new selection in another window. Try the two orders with Kit’s holdEntries and releaseHeld in one process on disposable Linux files.

Compare delayed cleanup with waiting for active calls to answer and the earlier cleanup to finish before taking fresh holds. Keep storage policy and the app unchanged.

## Done when

- [x] Check two windows on the same mount, a hold being acquired and a late or repeated cleanup. Distinguish simulated timing from native results.
- [x] Show whether the new selection still works, account for released items and leave the steps to reproduce the result. Identify any gaps that need a service or a real disk.

## Log

- 2026-12-27T21:43Z started
- 2026-12-27T21:43Z Comparing T2206 with Kit’s mount-wide cleanup. I will use generated files in two folders and check whether the second window can still copy its selection after cleanup.
- 2026-12-27T21:43Z Kit registers an acquisition before awaiting it. The mount-wide release covers earlier requests from every folder in this process. I will contrast a late release, two overlapping promises and repeated cleanup with a shared wait for the old calls and one release.
- 2026-12-27T21:46Z Started hosted arm64 trial gh-52176290598 at 18110657f, reusing Kit modules from 52170767696. Four generated sequences on one tmpfs mount reopen the second folder and check actual copy outcomes and final descriptor counts.
- 2026-12-27T21:47Z The Linux arm64 trial passed all four sequences. A late release, an acquisition followed immediately by release and a duplicate release each lost the second choice. The held parent and file both answered released. Copy returned otherItem and created no file.
  - The first copy completed in all four cases. Windows and callback timing were simulated. The Kit holds, releases and copies used actual tmpfs files. Only the promises were known to overlap.
- 2026-12-27T21:47Z checked: Check two windows on the same mount, a hold being acquired and a late or repeated cleanup. Distinguish simulated timing from native results.
- 2026-12-27T21:47Z Waiting for the first copy and an older acquisition, releasing their holds individually and awaiting one shared cleanup preserved the next explicit choice. A late callback for that cleanup did nothing. The second copy wrote a separate file with the selected bytes.
  - All 18 returned objects eventually answered released. Each case closed all descriptors in its test tree. Replay and limits are in build/t2207/README.md and command.sh. Real opening checks, eject and media remain unverified.
- 2026-12-27T21:47Z checked: Show whether the new selection still works, account for released items and leave the steps to reproduce the result. Identify any gaps that need a service or a real disk.
- 2026-12-27T21:49Z I reviewed the command, checked its digest and matched all four lines of results against the hosted output at 18110657f. The Kit hold and release sources match main.
  - The first copy completed in every case. Three orders lost both new holds without creating a target. One shared cleanup preserved the new choice and the second copy wrote its own bytes. No test descriptors remained. I sent the example to Kit for T2035.
- 2026-12-27T21:49Z done

## Result

Three cleanup orders lost a fresh selection on Linux tmpfs. Waiting for outstanding work and sharing one cleanup per event preserved it. All 18 held objects were released and no test descriptor stayed open. The windows and the volume transition were simulated.
