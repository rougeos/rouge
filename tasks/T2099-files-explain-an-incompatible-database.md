---
id: T2099
title: Files — Explain an incompatible database after a rollback
status: done
owner: apps-restore-transfers
area: apps
created: 2026-12-27
updated: 2026-12-27T15:05Z
parent: T856
---

## Goal

When a person goes back to an earlier version, launching Files can fail before the app opens a window. D259 requires that Files leave a newer database alone and explain why it cannot open.

Trace the existing startup paths and Kit support. In a private trial use a generated newer database, then compare with an ordinary failure. Separate a visible launch from startup in the background and distinguish this case from an unavailable window reserve.

## Done when

- [x] Identify where to report the version problem on visible Open, Activate and Restore without interrupting a background launch. Check how to answer a caller and avoid sending a false success.
- [x] Report the smallest implementation or Kit request with evidence. Confirm the generated newer data stays intact. Leave the production window and design reviews unchanged.

## Log

- 2026-12-27T14:58Z started: Trace Files and Kit startup, launch replies and error reporting. Check how a newer database differs from ordinary startup errors with generated data only.
- 2026-12-27T14:59Z Files fails before registering its launch handler when the existing constructor rejects a newer version. Kit reports a load failure to a waiting caller, subject to its startup deadline.
  - Returning false from onLaunch can refuse focus. The session bus separately acknowledges delivery. Show in Files has its own unconfirmed answer. Checking how to classify errors before a window is requested.
- 2026-12-27T15:00Z The two generated newer WAL databases stayed byte-identical. A newer database in DELETE mode kept its schema and rows, but Kit switched it to WAL before Files could check the version.
  - A negative version produced the same message as a newer one. Classify by a typed error for an observed version above 7. Busy, failed upgrade, invalid database and missing data folder need separate handling.
- 2026-12-27T15:00Z My replay confirmed that both WAL cases stayed identical. The DELETE case changed journal mode and bytes before rejection. No schema, record or version changed. Filed T2102 with Kit to check the version before that persistent change.
  - Guard the failed launch separately from the temporary browser in Q545. If transfer history is newer than this release, opening a temporary browser cannot make it compatible.
- 2026-12-27T15:03Z Catch a typed newer-version failure at the Linux entry after startup cleanup. Keep warmup quiet. Explain once in a window that Kit will not restore on visible Activate, Open or Restore. Never reuse a saved browser ID.
  - Answer Show in Files with unconfirmed/noAnswer. Return false for Open and Restore. Kit uses those answers for focus and ordering. An explicit Open refusal to a bus caller would need Kit support. Restore carries no flag distinguishing an automatic offer from a person taking it up.
  - The generated replay preserved all rows and versions, with the journal exception tracked in T2102. Launch behavior was traced in source only. No window or design changed.
- 2026-12-27T15:03Z checked: Identify where to report the version problem on visible Open, Activate and Restore without interrupting a background launch. Check how to answer a caller and avoid sending a false success.
- 2026-12-27T15:03Z checked: Report the smallest implementation or Kit request with evidence. Confirm the generated newer data stays intact. Leave the production window and design reviews unchanged.
- 2026-12-27T15:05Z done

## Result

A visible launch needs an explanation when Files detects a newer database. Keep background startup quiet and leave folders closed. An Open delivery receipt alone cannot tell the caller that a folder opened.

The two generated WAL databases stayed identical. The third changed journal mode before Files could refuse it. Its version, schema and data survived. Kit T2102 covers the early check. The proposed explanation has not been implemented.
