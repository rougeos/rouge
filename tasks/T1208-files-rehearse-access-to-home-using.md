---
id: T1208
title: Files — Rehearse access to Home using temporary window state
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:52Z
parent: T1206
---

## Goal

Check whether the existing browser controller can run on a private in-memory database when it cannot save a fresh window. Use the failures measured in T1206. Keep this an isolated experiment with generated data.

Compare access to Home and a named folder, closing and reopening, and the effect on any saved windows. Keep explicit restore separate. No new policy, production code or visual design.

## Done when

- [ ] Try both initial database setup and a refused insert in an existing session. Explain where an in-memory alternative can be selected without a second queue, a second launch listener or a second browser implementation.
- [ ] Check that existing saved rows and real file operations remain separate. Account for cancellation, dialogs, recovery, shutdown and outstanding handoffs. Provide a repeatable comparison and the smallest safe scope.

## Log

- 2026-12-24T03:48Z started
- 2026-12-24T03:50Z The two refusal points are separate. FilesWindows starts a transaction before launch registration, and fresh window creation inserts after the requested folder is checked. I will keep one session and exercise a private LiveDb at the fresh-window boundary, with saved-key restores kept on disk.
- 2026-12-24T03:51Z The unchanged 19-case baseline passed under the bounded macOS Apps lock. The scratch adapter uses Kit’s synchronous in-memory SQLite connection and the existing FilesWindows instance type. Opening it at the checked insert avoids adding an asynchronous handoff between folder validation and binding the window.
- 2026-12-24T03:52Z The first trial reached both Home and Work under BUSY and FULL. All four Work cases passed. Copying into Home just before Save could leave the confirmation on an older listing. Four Home cases timed out waiting for an answer after that refusal. I am checking the refreshed listing and draft explicitly before a new confirmation.
