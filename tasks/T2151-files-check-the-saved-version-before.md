---
id: T2151
title: Files — Check the saved version before opening the window database
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:34Z
parent: T1207
---

## Goal

Use the T2102 reader in the Kit 43 candidate to protect a newer Files database during a rollback (D259). Turn the T2136 trial into a small caller change with regression checks using the actual Files opening path.

Keep the guard inside each write transaction. Leave startup presentation, window fallback and the choice of storage unchanged. Bring this to Kit after the reader lands.

## Done when

- [ ] A newer database is refused by version before opening, including a newer version only in its write ahead log. The stored contents and journal stay intact. A supported database still opens.
- [ ] Exercise a change after opening, preserve other errors and show the new check catches the prior caller. Report the local checks, what waits on Kit 43 and what needs the installed app.

## Log

- 2026-12-27T17:34Z started
