---
id: T1195
title: Files — Check which press opens a document after the selection changes
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:13Z
parent: T644
---

## Goal

Kit T1191 captures the last press when Files calls Open. T1054 waits for the new row to render before it submits a document. A possible Quick Look action in T1189 would also need to recheck a file before opening it.

Check the normal controller calls against the proposed Kit behavior. Give Kit a small example if another press can intervene. Keep the registered designs and shipping sources intact.

## Done when

- [x] Measure when a single row, several selected files and a selected viewer reach the public launch call. Include a changed row, a retired request and the delayed identity check from T1189. Use generated files and a recording launcher.
- [x] Separate observed call order from assumptions about native focus. Identify any case in which only Kit could preserve the original press and give the smallest example. No live launch or design change.

## Log

- 2026-12-24T03:06Z started
- 2026-12-24T03:06Z The T1054 hooks on main match the proposed Kit branch. A Table invocation sets pending and checks the row again in a layout effect. Direct Open, group Open and choosing a viewer call Kit before awaiting a reply. I am tracing those boundaries with generated rows, including a change of selection while the row is pending.
- 2026-12-24T03:09Z Direct Open, group Open, and the viewer choice reached Kit before the action returned. The public calls and the recording host were consecutive in every trace. Choosing a default called Open With before the recording save.
  - Across 24 ordinary Table invocations, the handler returned first and Open ran in the next layout phase. All preceded a separate setImmediate marker. An intentionally suspended render let a later marker arrive first. A changed selection or listing invalidated the waiting invocation. The delayed identity trial also saw the later marker.
- 2026-12-24T03:10Z Coordinator replayed 26 cases. All 12 normal Table invocations reached the recording host before the next marker. A suspended render or a delayed identity match reached it after a second marker. Changed files, retired requests and stale listings did not launch.
  - Kit confirmed T1191 would use the later input inside Files. Filed T1198 with the reproduction. Native focus is unverified.
- 2026-12-24T03:11Z The final replay passed all 26 cases and both additional same-stack controls. Cancel immediately retired an old viewer action. Changing the selection and forcibly invoking that action in the same stack before render still sent the earlier file once. A committed change suppressed it. Recheck the live selection when wiring that prompt.
  - The smallest Kit example is an Open press on A, a pending identity check, a second unrelated press, then the successful check and launch of A. The last marker has changed before the public call, though the exact file is correct. Only Kit can retain the first press across the wait. No real press, native token, launch or focus was exercised. Evidence in build/t1195/README.md.
- 2026-12-24T03:11Z checked: Measure when a single row, several selected files and a selected viewer reach the public launch call. Include a changed row, a retired request and the delayed identity check from T1189. Use generated files and a recording launcher.
- 2026-12-24T03:11Z checked: Separate observed call order from assumptions about native focus. Identify any case in which only Kit could preserve the original press and give the smallest example. No live launch or design change.
- 2026-12-24T03:13Z done

## Result

All 26 controller cases passed on replay. A direct Open reached Kit during the press. A held render or file check let another press arrive first.

Kit confirmed that the later press in Files can determine activation. T1198 has the example. T644 retains the stale choice check. No native window focus was measured.
