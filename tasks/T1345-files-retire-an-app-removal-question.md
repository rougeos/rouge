---
id: T1345
title: Files — Retire an app removal question when its browser closes
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T771
---

## Goal

T1300 found that a retained Start or Cancel can still reach Kit between closing a browser and unmounting it. T1301 now adds app removal, and T1339 gives the browser a way to check its lifetime even if closing could not delete the saved row.

Check whether a delayed answer or an old confirmation can submit a new request in that interval. If so, use the existing lifetime to prevent it. A job Files has already sent still needs its result and a fresh inventory. Keep the two choices separate and the current design intact. Use generated data only.

## Done when

- [x] Check the actual window owner and the app list, with two browsers. Include close, quit, failed row deletion and reopening before the reply. Distinguish a retained handler called by the test from a native press.
- [x] Count starts, cancellations, inventory reads and removal submissions before and after closing. Keep other windows usable. Preserve accepted requests and refuse stale ones. Verify any code change with types, structure and both Linux runs.

## Log

- 2026-12-24T08:49Z started
- 2026-12-24T08:51Z Reproduced before editing production on ab898fbd2. With real FilesWindows and in-memory SQLite, each held callback added one Start, one Cancel, one inventory read and one submission to a generated recipient after finish and before unmount.
  - This occurred for ordinary Close, Quit, ending and a forced SQLite deletion refusal. The second browser remained usable. The harness calls retained JavaScript handlers directly and makes no claim that native input arrives in that gap.
- 2026-12-24T08:55Z Using T1343’s close signal in a disposable archive retired the existing visit synchronously. Retained actions added zero Start, Cancel, List or removal requests in all four closure cases. A recipient ignoring abort could not open a question before unmount or after a same-key replacement. An old deselection left the fresh question intact.
  - A confirmation made before Close still followed its session preflight through one Remove, one Watch and a final List. Files strict types and controller structure passed. 102 applicable checks passed, including five new regressions. Ten Linux cases were skipped on macOS. The two-file patch is ready for review after T1343.
- 2026-12-24T08:55Z checked: Check the actual window owner and the app list, with two browsers. Include close, quit, failed row deletion and reopening before the reply. Distinguish a retained handler called by the test from a native press.
- 2026-12-24T08:57Z I replayed all six before and after cases using the signed T1343 source. No new request survived close, and one confirmed removal still reached the final inventory read. Files types, structure and 102 applicable tests passed. Ten await Linux.
  - Signed d7ea8942f after c1cc6dbac and sent both to Kit.
- 2026-12-24T08:57Z blocked: Awaiting the two Linux runs and landing by Kit. This checks controller callbacks only.
- 2026-12-24T09:03Z Local Linux arm64 at d7ea8942f passed all five new cases and all 396 applicable checks. This uses generated app replies and includes the case in which deleting the old browser row failed.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified 647099259 on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: Count starts, cancellations, inventory reads and removal submissions before and after closing. Keep other windows usable. Preserve accepted requests and refuse stale ones. Verify any code change with types, structure and both Linux runs.
- 2026-12-24T10:26Z done

## Result

Files withdraws a pending app question when the browser closes. A submitted app removal still belongs to the service. Landed in 647099259.
