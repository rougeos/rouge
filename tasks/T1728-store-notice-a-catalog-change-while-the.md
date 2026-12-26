---
id: T1728
title: Store — Notice a catalog change while the search stays open
status: done
owner: Store inventory agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:06Z
parent: T1727
---

## Goal

The OS inventory and Watch now carry the same sourcesMark on the T1707 branch. When those values diverge, the Store can no longer trust that an old search result belongs to the currently enabled source. A database transaction cannot close that gap (T1725).

Use the existing Store subscription to update local inventory even with no app selected. Coordinate with T1652 so a change to open apps and a change of catalog can share a local read. A local update must never look up an install offer on the network.

## Done when

- [x] Exercise initial loading, reconnect, delayed replies, missing observations and repeated equal events. Check that two changes arriving together do not start competing reads. A failure cannot trigger an endless retry.
- [x] Connect to the T1727 reader and check a disabled or replaced source and a changed catalog under the same name. Do not accept a previous press or icon for the new result. Preserve the query and any independent source whose identity is still known.

## Log

- 2026-12-26T17:27Z started
- 2026-12-26T17:28Z The two upstream Store fixtures plus T1652 previously failed seven controls even without T1727. Matched each initial Watch to the generated List and explicitly sent missing marks where the test needs them. All 155 prior controls now pass together. Keeping this test-only change separate.
- 2026-12-26T17:30Z I repeated the new initial observation controls, with and without the saved index. The existing controller cases passed in both runs. Check Watch and List changes during a read separately.
- 2026-12-26T17:31Z Three new mounted controls failed with the prior controllers. A retained row still opened before render, a source-only change did not reread, and missing or failed readings could not recover through a changed catalog observation. The shared Watch now checks both values and the mounted replay passes 158/158 with no extra Look or mutation. Checking late replies and recovery through a reconnect.
- 2026-12-26T17:32Z checked: Exercise initial loading, reconnect, delayed replies, missing observations and repeated equal events. Check that two changes arriving together do not start competing reads. A failure cannot trigger an endless retry.
- 2026-12-26T17:32Z checked: Connect to the T1727 reader and check a disabled or replaced source and a changed catalog under the same name. Do not accept a previous press or icon for the new result. Preserve the query and any independent source whose identity is still known.
- 2026-12-26T17:32Z The fourth control held a List from an older source and a late Look. Neither could restore a retired offer or source. The isolated replay passes 159/159, including the four failures on the unchanged controller. Both subscribers preserved the query and independent source after local reconciliation. Type and controller checks pass. No installed service or user interface was exercised.
- 2026-12-26T17:36Z I replayed the combination against the T1707 service reader. The revised observations alone passed 155 checks. The four new cases failed on the previous code and all 159 passed with the change, along with strict types and four controller checks.
  - This was an offline Store test. The local List and Watch still need checking with the installed service.
- 2026-12-26T17:36Z blocked: Waiting with T1652 and T1727 for the new service fields in T1448 and T1707. Verify the combined change on Linux and the installed service.
- 2026-12-26T18:30Z T1652 landed in 4995895dc with both Linux suites green. The combined catalog reader still needs OS T1707 on main. Check the public reader and both Store changes together at that point.
- 2026-12-26T18:30Z blocked: Waiting with T1727 for the catalog fields in OS T1707. Verify the combined change on Linux and the installed service.
- 2026-12-26T19:36Z T1760 handles loss of a previously known aggregate mark with one local List. The delayed first answer no longer starts an offer lookup. Both reader combinations passed the 162 Store tests locally.
- 2026-12-26T20:40Z unblocked: T1707 is on main in 0fac40097. T1760 now checks both Store changes together.
- 2026-12-26T20:40Z blocked: Waiting for the combined branch in T1760 and the two Linux checks. Keep new catalog imports separate until T1765 and T1766.
- 2026-12-26T20:45Z At df5f52d67 a first Watch with an unknown mark could leave old listings selectable. At 762f11d3a it prevents the press immediately, requests a single local check and keeps the independent source available afterward. Sent both commits to Kit.
- 2026-12-26T20:48Z Kit accepted the correction as 97a052ea8 for build 32. The branch for the two processor checks has the same Store tree. Installed verification remains separate.
- 2026-12-26T20:59Z I checked both Linux summaries for 1e7f1ae9c, arm64 52006506299 and x86_64 52006511815. On each, all 164 Store and 58 live query tests passed. Of 141 system tests, 140 passed and one needed a user service manager. No failures.
  - The Store and lock file match 762f11d3a. The full tree matches the Kit 32 candidate 97a052ea8.
- 2026-12-26T20:59Z blocked: Waiting for Kit to land build 32. New catalog imports are separate in T1765 and T1766.
- 2026-12-26T21:06Z unblocked: Kit 32 landed on main. I verified the signatures of e3cdce65a and 29a9b5617. Apps, Kit, the compositor and both package manifests match the Linux test tree at 1e7f1ae9c.
- 2026-12-26T21:06Z done

## Result

The Store retires stale selections and checks the local inventory when the source information changes or the first Watch lacks its mark. A simultaneous check of open builds can share that read. Live imports and the installed window remain separate.
