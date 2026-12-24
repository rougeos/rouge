---
id: T1294
title: Files — Check Stop while a folder copy is changing files
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:03Z
parent: T797
---

## Goal

Files keeps a folder copy active through its last directory check in T1237. Verify that Stop reaches the work between files as well as during a file. A late answer to a conflict or delayed progress must not start another file or hide a different transfer.

Use a private generated folder with real file operations where possible. Leave the source, completed files and anything another writer added intact for comparison. No deletion policy, published folder commands or changes to the design. T1170 still asks what to offer for the partial folder.

## Done when

- [x] Exercise Stop during a child copy, at a child boundary, during a pending choice and during final verification. Include Finish Then Quit, another active copy and both an isolated and a combined view. Distinguish sent bytes from files actually committed.
- [x] Compare the source and destination after every late answer. Account for the exact point beyond which Stop cannot prevent publication. Reproduce any stale progress, early registration clear, lost work or misleading completion and propose the smallest fix.

## Log

- 2026-12-24T06:56Z started
- 2026-12-24T06:58Z Tracing T1237 at 81b3b9c54. The queue accepts confirmed bytes from failures and conflicts, but drops the same count from a canceled result or a late conflict converted to canceled. Checking both against disk with a second active job.
- 2026-12-24T07:01Z Linux arm64, private source and destination on separate tmpfs mounts. A real child stopped after a 1 MiB progress sample. Only the earlier 32,768-byte file remained, but the signed aggregate returned 0 bytes. Stop between children, after publication, on a delayed conflict and during finalization showed the same loss of credit.
  - An already displayed conflict retained 32,768. No late action relaunched work and the second reading and hold remained intact. Checking the private correction and publication boundary.
- 2026-12-24T07:03Z Two Linux arm64 runs each matched 11 paired scenarios and 134 fixture comparisons. Seven signed outcomes showed zero despite earlier writes. Already waiting conflicts, final failure and success kept their counts.
  - The private probe validates committed bytes before suppressing a late conflict and allows explicit canceled credit. It matched disk in every case. Scoped types and 118 transfer checks passed.
  - Stop cannot guarantee prevention after the last native cancellation check between sync and publication. A held success had 98,304 bytes already visible before the answer. No later child started. Separate and combined readers agreed and the other job retained its rate and work hold. The walk, clock, interruptions and host were controlled.
- 2026-12-24T07:03Z checked: Exercise Stop during a child copy, at a child boundary, during a pending choice and during final verification. Include Finish Then Quit, another active copy and both an isolated and a combined view. Distinguish sent bytes from files actually committed.
- 2026-12-24T07:03Z checked: Compare the source and destination after every late answer. Account for the exact point beyond which Stop cannot prevent publication. Reproduce any stale progress, early registration clear, lost work or misleading completion and propose the smallest fix.
- 2026-12-24T07:03Z blocked: Awaiting Apps review of the generated Stop comparisons. T1298 tracks the narrow accounting change.
- 2026-12-24T07:03Z Coordinator repeated all 11 pairs. The same seven showed zero after Stop. The probe matched all 134 disk comparisons, including 98,304 bytes after delayed success. Implement the accounting correction in T1298 separately from the owner’s choice on folder cleanup.
- 2026-12-24T07:03Z done

## Result

The queue discarded confirmed bytes when Stop won and when Stop suppressed an incoming conflict. The original and proposed cases matched on disk. T1298 carries the correction and regression coverage.
