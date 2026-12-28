---
id: T1837
title: Files — Preserve a restore offer while a folder is opening
status: done
owner: Files launch agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:26Z
parent: T1709
---

## Goal

T1834 found that Files discards a restore offered during a failed Open. The stored visit survives, but there is no browser. Try a small correction in a private archive. A successful Open must still win.

Compare with Kit’s T1806 delivery rules. The injected order alone does not establish a fault on sign-in. Leave the preview and shared code unchanged.

## Done when

- [x] Show recovery of the offered saved folder after a refusal and preserve successful Opens in either order. Check repeated offers, the next Open and quitting while the read is pending. Each launch gets one answer. No extra browser or claim on a closed window.
- [x] Supply a minimal draft, a failing and passing replay, and limits on holding a restore. Identify which orders need desktop confirmation and recommend whether the draft belongs on main.

## Log

- 2026-12-26T23:17Z Kit reviewed ea42ca79e. Restore precedes Open if they arrive from the same desktop question. A second question can still return an offer while the first Open is unresolved. The initial request can also time out before the compositor knows the list.
  - Keep the correction local to Files. Preserve the existing desktop time limits.
- 2026-12-26T23:18Z Kit agreed to leave delivery and timing unchanged. T1839 will document that an app may receive an offer before finishing another launch. Files owns the correction. T1806 keeps the late activation fix and the installed check.
- 2026-12-26T23:18Z started
- 2026-12-26T23:20Z Kit T1839 confirms later offers may overlap an unresolved Open. Files currently drops the offer before checking its placement.
  - I am adding a regression to the existing launch fixture, with a saved window using a different private key from its placement. The candidate will preserve a successful Open and keep a pending offer separate from the row retired on Close.
- 2026-12-26T23:21Z The new tests alone on aad281b83 reproduce the failure. Opening Work passed. Opening a missing folder returned false, but the overlapping Restore returned undefined instead of the saved placement.
- 2026-12-26T23:23Z The first candidate passes the two initial cases and controls for repeating the same placement, explicit Close, Quit and replacement of a saved key while Open is held. The handler answers undefined when the successful Open makes the held offer unnecessary.
  - I am checking queued Opens and what Kit sends at the recording boundary. A placement ID is not a private database key.
- 2026-12-26T23:25Z Final private checks on aad281b83 passed all six focused cases, all seventeen recording-host orders and strict Files types. Launch, navigation and window-state suites passed 159 with 21 platform skips.
  - Closing the provisional frame while the saved folder is being read cancels the offer without retiring its row. Both orders of a queued second Open preserve its fresh placement. Kit can attach the newly created root to an undefined answer.
- 2026-12-26T23:25Z checked: Show recovery of the offered saved folder after a refusal and preserve successful Opens in either order. Check repeated offers, the next Open and quitting while the read is pending. Each launch gets one answer. No extra browser or claim on a closed window.
- 2026-12-26T23:25Z I repeated the failing original case and checked the revised draft. Six focused cases, seventeen launch sequences, strict types and 159 related tests passed. The related tests skipped 21 platform cases.
  - Kit may attach a fresh window to an unnamed answer. The backend consumes the restore answer without bringing a second window forward. This is distinct from a late Activate, which Kit handles in T1806.
- 2026-12-26T23:26Z A separate control reverted just the provisional Close guard in the private copy. The saved visit disappeared, and the new assertion caught it.
  - Recommend the correction for main after review and Linux checks. It holds at most one offer behind the ordinary queue. A stalled read or busy queue can delay it. Any future T1678 cleanup must exclude the held row and placement.
  - T1806 still covers installed launch order, the existing wait limit, placement, focus and late activation. The private patch and replay are ready for review.
- 2026-12-26T23:26Z checked: Supply a minimal draft, a failing and passing replay, and limits on holding a restore. Identify which orders need desktop confirmation and recommend whether the draft belongs on main.
- 2026-12-26T23:26Z done

## Result

I reproduced the missing restore and the separate loss of a saved row on provisional Close with the guard removed. Both controls passed with the correction. T1841 covers the work branch and Linux checks.
