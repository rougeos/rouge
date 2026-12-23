---
id: T1005
title: Files — Recheck chooser handoff after Kit corrected cancellation
status: done
owner: t1005-files-handoff
area: apps
created: 2026-12-23
updated: 2026-12-23T20:03Z
parent: T659
---

## Goal

T966 found an abort signal on a normal Open or Save. Kit changed request completion in T935. Recheck the real Files controller against the revised Kit code with a controlled recipient. Keep the chooser independent of a live desktop.

## Done when

- [x] Demonstrate the difference between the old and new Kit behavior. Check successful Open and Save, cancellation during a slow choice, a lost caller and teardown with more than one active dialog.
- [x] Account for every held choice through delivery or release. Report any integration change to Kit. Keep the real bus and installation checks separate.

## Log

- 2026-12-23T19:58Z started: Replaying T966 in new scratch with the same Files source on both sides of Kit’s completion change. The recipient is controlled and no desktop services participate.
- 2026-12-23T19:59Z Pinned Files at current main 1140d279c for both sides. Kit 625e180be contains cc8830531, which removes ended.abort() from the completion path. The explicit caller-ended event still aborts. Measuring the order before settlement and holding two choices during teardown.
- 2026-12-23T19:59Z The first typecheck found that current Files needs tellReaders from live-query. The older T935 checkout lacks that export. Keep main’s live-query fixed on both sides and compare the two Kit request sources directly.
- 2026-12-23T20:00Z Both strict typechecks now pass. Pilot replay of 15 dialogs each on local Linux arm64 observed an abort immediately before all five successful deliveries on 83b310928. On 625e180be the same deliveries had none. Only the three lost callers aborted. Repeating with attempt-level accounting.
- 2026-12-23T20:02Z The 20 paired runs completed. All 100 successful handoffs per side delivered the intended choice. All 100 on 83b310928 saw abort after return, zero on 625e180be. Removing the single ended.abort() line makes the bundles identical.
  - T935 now has f7eadf24c. Its host takes a request by ID and suppresses calls for ended turns. Replaying that interface as well, distinguishing releases requested by Files from those reaching the host.
- 2026-12-23T20:03Z Ran 20 trials per Kit revision with strict typechecks. Each had 300 dialogs and 100 successful deliveries. All three aborted the 60 lost callers. Neither 625e180be nor f7eadf24c aborted a successful answer.
  - The bridge released each of seven unsuccessful attempts exactly once per trial. At f7eadf24c Kit suppressed two host releases and three late settlements for ended turns. Zero choices left held. One pending and one held were disposed during each shutdown.
  - No Files adapter change found. Use a matching native module for f7eadf24c’s takeFileRequest and listFileRequests. JS rehearsal only. Evidence in build/t1005/README.md, trio.log and summary.json.
- 2026-12-23T20:03Z checked: Demonstrate the difference between the old and new Kit behavior. Check successful Open and Save, cancellation during a slow choice, a lost caller and teardown with more than one active dialog.
- 2026-12-23T20:03Z checked: Account for every held choice through delivery or release. Report any integration change to Kit. Keep the real bus and installation checks separate.
- 2026-12-23T20:03Z I checked the adapter, all 60 trial records and the 120 expected shutdown diagnostics. The summaries match. Sent the results and the new release counts to Kit.
- 2026-12-23T20:03Z done

## Result

With Files fixed at 1140d279c, Kit 83b310928 signalled cancellation before all 100 successful answers. Kit 625e180be and f7eadf24c did so for none. All 60 caller losses still cancelled on each version.

Each trial finished with no choices held. No change to the proposed Files adapter is needed. Use the matching native module for f7eadf24c. T659 and T935 still cover actual display, transport and access.
