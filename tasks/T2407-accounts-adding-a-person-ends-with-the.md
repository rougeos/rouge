---
id: T2407
title: Accounts: adding a person ends with the recovery key kept
status: done
owner: t1897-show
area: kit
created: 2026-12-28
updated: 2026-12-28T16:00Z
parent: T1830
---

## Goal

The accounts service of the base's next image adds a person in two steps. It answers with the recovery key, and makes the account only when the app has said that somebody keeps the key.

The framework's call for adding a person is written for one step, so with that image it would fail. No app of ours adds people yet, so nobody meets it today. It has to be right before Settings gets its page for people (T498, T1830).

The setup of a new computer shows a recovery key already (T1817). This should be the same way for an app as there.

## Done when

- [x] An administrator's app adds a person: it gets the recovery key once, and the account exists only when the app has said that the key is kept
- [x] The same for a new recovery key of one's own
- [x] An app that closes, waits longer than the service allows, or loses the connection between the two steps is told that nothing has changed, or that it is not known, as the service's own words have it
- [x] The key is in no log, no error and no message, and the framework keeps no copy after the end

## Log

- 2026-12-28T14:51Z started
- 2026-12-28T14:55Z Pushed kit/t2407-add-confirm 6d1c2d958: add and newRecoveryKey answer with the key, and Confirm goes on the same connection; leave, lapsed, and the reason lapsed. Node tests of packages/system on the Mac: 452 pass, 0 fail, 47 skipped; five faults each seen red. Types clean for these files.
  - The gap, written on both calls: the key passes through the app's program, as in the setup, and only Settings is to ask for one. To come: a task for a recovery key drawn by the framework itself, as the password's field is (the coordinator's to make).
- 2026-12-28T14:57Z Kit coordinator: read, and in the 63rd joint build. The gap (a key drawn by the framework itself) gets its own task when Settings' page for people is designed.
- 2026-12-28T15:45Z The gap is T1984: a recovery key that the framework draws itself.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z checked: An administrator's app adds a person: it gets the recovery key once, and the account exists only when the app has said that the key is kept
- 2026-12-28T16:00Z checked: The same for a new recovery key of one's own
- 2026-12-28T16:00Z checked: An app that closes, waits longer than the service allows, or loses the connection between the two steps is told that nothing has changed, or that it is not known, as the service's own words have it
- 2026-12-28T16:00Z checked: The key is in no log, no error and no message, and the framework keeps no copy after the end
- 2026-12-28T16:00Z done

## Result

On main with the 63rd build. Adding a person, and a new recovery key of one's own, end only when somebody has said that the key is kept. A key that the framework draws itself, so that no app's program sees it, is T1984.
