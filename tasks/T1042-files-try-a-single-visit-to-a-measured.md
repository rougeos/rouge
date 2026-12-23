---
id: T1042
title: Files — Try a single visit to a measured entry from Storage
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:06Z
parent: T802
---

## Goal

T1040 found that a request for the current folder leaves the old selection in place. A filter can also hide the requested item. Try one reversible visit using existing navigation and saved selection evidence.

Use generated data and a controlled request while Kit T1041 and OS T803 consider their interfaces. Keep the Storage design and policy open. No changes to ordinary Open.

## Done when

- [x] Exercise actual Files navigation with a hiding filter and a different selection, both in the current folder and from another folder. Show where Back returns and whether the saved selection is correct after restart.
- [ ] Change the folder, selection, file or request while identity is pending. Refuse a missing or replaced item. Record what the browser, history and database actually show, including any intermediate write or stale result.
- [ ] Review the smallest change needed to make one guarded visit. Report what cannot be guaranteed without Kit and OS. Keep the trial outside tracked app code.

## Log

- 2026-12-23T21:02Z started: Replaying a controlled exact-entry request with real Files navigation, saved selection, Back and restart. Comparing the existing calls and one guarded visit.
- 2026-12-23T21:03Z The current navigation go ignores same-folder targets. Clearing a search first can itself write an empty selection. I will record SQLite updates alongside the browser commits, then reopen the same saved key.
  - The trial uses b54c1edc3 with T1019 and the joint parent 561377b63. Only isolated generated folders and database copies are used.
- 2026-12-23T21:06Z On T663, go to the current folder changed nothing. Setting the selection alone persisted a hidden item. Clearing the filter first produced one browser update and three SQLite writes, with an empty selection first and no Back entry.
  - The trial visit worked from both folders. Back restored the old filter, selection and direction. Forward and restart of the saved key showed the exact raw name. Saving the matched identity in the same write removed the pending marker.
- 2026-12-23T21:06Z checked: Exercise actual Files navigation with a hiding filter and a different selection, both in the current folder and from another folder. Show where Back returns and whether the saved selection is correct after restart.
