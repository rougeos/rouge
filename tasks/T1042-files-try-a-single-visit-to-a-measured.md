---
id: T1042
title: Files — Try a single visit to a measured entry from Storage
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:09Z
parent: T802
---

## Goal

T1040 found that a request for the current folder leaves the old selection in place. A filter can also hide the requested item. Try one reversible visit using existing navigation and saved selection evidence.

Use generated data and a controlled request while Kit T1041 and OS T803 consider their interfaces. Keep the Storage design and policy open. No changes to ordinary Open.

## Done when

- [x] Exercise actual Files navigation with a hiding filter and a different selection, both in the current folder and from another folder. Show where Back returns and whether the saved selection is correct after restart.
- [x] Change the folder, selection, file or request while identity is pending. Refuse a missing or replaced item. Record what the browser, history and database actually show, including any intermediate write or stale result.
- [x] Review the smallest change needed to make one guarded visit. Report what cannot be guaranteed without Kit and OS. Keep the trial outside tracked app code.

## Log

- 2026-12-23T21:02Z started: Replaying a controlled exact-entry request with real Files navigation, saved selection, Back and restart. Comparing the existing calls and one guarded visit.
- 2026-12-23T21:03Z The current navigation go ignores same-folder targets. Clearing a search first can itself write an empty selection. I will record SQLite updates alongside the browser commits, then reopen the same saved key.
  - The trial uses b54c1edc3 with T1019 and the joint parent 561377b63. Only isolated generated folders and database copies are used.
- 2026-12-23T21:06Z On T663, go to the current folder changed nothing. Setting the selection alone persisted a hidden item. Clearing the filter first produced one browser update and three SQLite writes, with an empty selection first and no Back entry.
  - The trial visit worked from both folders. Back restored the old filter, selection and direction. Forward and restart of the saved key showed the exact raw name. Saving the matched identity in the same write removed the pending marker.
- 2026-12-23T21:06Z checked: Exercise actual Files navigation with a hiding filter and a different selection, both in the current folder and from another folder. Show where Back returns and whether the saved selection is correct after restart.
- 2026-12-23T21:07Z Holding the second identity read after admission exposed a race. A replacement of equal size could become the saved selection on restart. An immediate quit could also leave an unchanged item hidden.
  - The trial stored the identity already matched locally with the visit. That fixed both restarts. A live listing and Forward could still highlight a replacement by name, so those need their own checks.
- 2026-12-23T21:07Z checked: Change the folder, selection, file or request while identity is pending. Refuse a missing or replaced item. Record what the browser, history and database actually show, including any intermediate write or stale result.
- 2026-12-23T21:08Z Replay and per-case traces are in build/t1042. The three models reproduced 19, 17 and 17 cases on each of the two Linux arm64 trees. Missing and replaced entries, including a parent change with the original child linked, left the browser and database intact.
  - Changes to folder, selection, committed filter, request and session defeated delayed replies. A filter-only edit in the same render batch was lost. Invalidate a pending request at input time and retain the measured proof through history and listing changes.
  - T803 still needs a comparable parent and item reference. T1041 needs the receiver outcome before a reveal can be confirmed. No native presentation, scrolling, permissions or x86_64 checks.
- 2026-12-23T21:08Z checked: Review the smallest change needed to make one guarded visit. Report what cannot be guaranteed without Kit and OS. Keep the trial outside tracked app code.
- 2026-12-23T21:08Z blocked: Ready for Apps coordinator review of the scratch replay and proposed safeguards. No app code changed.
- 2026-12-23T21:08Z started: Separating a delayed observation start in the trial from a normal pause inside the second native identity read.
- 2026-12-23T21:08Z Correction to the previous held-read observation. Only an artificial pause before observeSelection began allowed a refreshed replacement to become the saved proof. No such race was reproduced in ordinary persistence.
  - Pausing inside identify, both before and after the native result, preserved the listing guard. A replacement cleared the pending proof to NULL and was hidden on restart. Live refresh and Forward still highlighted the replacement. Forward also saved its proof.
  - The expanded replay passed 21, 19 and 17 checks per tree.
- 2026-12-23T21:08Z blocked: Revised replay ready for Apps review. The artificial delay and production identity checks are reported separately.
- 2026-12-23T21:09Z done

## Result

Reviewed 57 checks on each of two Linux arm64 source trees. A single checked visit restored the original search, selection and order on Back. Saving the matched identity in the same update also survived an immediate restart.

A replacement reached the saved proof only with an artificial pause before the reader began. The native read rejected the changed listing. Forward still selected a replacement by name. T1049 checks ordinary history separately.

The controlled view did not verify presentation. Kit T1041 covers the reply after the item is shown. No installed behavior changed.
