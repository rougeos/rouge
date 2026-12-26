---
id: T1368
title: Files — Retire conflicting removal questions across windows
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1365
---

## Goal

A new List for the same app can report a different installation set while an earlier question is open in another Files window. In T1365, confirming that old question dismissed the current one. A late List could also revive the earlier question.

Keep each answer tied to the installation it described. Invalidate a conflicting earlier choice on a later confirmed read. When the evidence is ambiguous, never infer the installation from reply order alone. Keep the existing fresh preflight and service checks.

## Done when

- [x] Cover a changed secondary installation, delayed replies in both orders, cancellation and closing a reader. An obsolete answer cannot dismiss or submit a current choice. Unchanged sets, including a build change, and other apps keep their questions.
- [x] Replay the two browsers with a competing Store operation. Only an explicit, current confirmation may send a removal. Keep data erasure unavailable. Check both Linux targets and landing with Kit.

## Log

- 2026-12-24T09:37Z started
- 2026-12-24T09:39Z Five generated checks reproduced obsolete questions on be8139882, including the late reply after the later window closes or cancels. The equivalent-set control passed with reordered branches and a different build.
- 2026-12-24T09:40Z The first candidate passed all 46 targeted checks and the 23-case Store replay. The four stale-question cases changed as intended. The older action closed or never appeared. The newer question could send the new installation set once. The private sender refused data deletion before transport.
- 2026-12-24T09:40Z The final candidate passed strict Files types, 46 controller tests and all 23 mounted Store cases twice with identical records. The baseline failed five of the six new checks. A failed transport retires only its local question. A successful List with no usable target invalidates obsolete questions for that app.
  - The replay, evidence and review patch are in build/t1368. The sender, preflight and service checks are unchanged. No live service or app data was used. Linux checks and landing remain with the coordinator.
- 2026-12-24T09:40Z checked: Cover a changed secondary installation, delayed replies in both orders, cancellation and closing a reader. An obsolete answer cannot dismiss or submit a current choice. Unchanged sets, including a build change, and other apps keep their questions.
- 2026-12-24T09:42Z Reproduced the five original failures and the unchanged-set control. Reviewed and signed e89cbfb8e on be8139882. All 46 targeted tests passed here and on Linux arm64. All 23 Store cases matched byte for byte, including the refused data deletion.
  - Request order protects the later choice. It cannot establish what is still installed. The preflight and OS comparisons stay in place.
- 2026-12-24T09:42Z blocked: Sent to Kit for a joint run. Awaiting Linux arm64, x86_64 and landing.
- 2026-12-24T11:32Z Matched the reviewed changes to 63d4df3ed in T1373. The Apps code was unchanged through 1bd7fb761. Both targets passed 808 app tests and the same 65 Files window checks in run 51562471688.
- 2026-12-24T11:32Z blocked: Both Linux checks passed. Waiting for the Kit landing in T1373 and comparison with main.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 63d4df3ed in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Replay the two browsers with a competing Store operation. Only an explicit, current confirmation may send a removal. Keep data erasure unavailable. Check both Linux targets and landing with Kit.
- 2026-12-24T12:37Z done

## Result

Competing app changes retire an old removal question across Files windows. Removing saved data still needs OS support in T770. Landed in 6f1f9640f.
