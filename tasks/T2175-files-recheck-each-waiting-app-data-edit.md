---
id: T2175
title: Files — Recheck each waiting app data edit against the account reader
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:16Z
parent: T771
---

## Goal

Connect the T2146 queue trial to Kit’s accepted account reader in b4426fca6 (T2154). Files can still see the old preference after another window changes it. Ask for a fresh reading before each pending edit.

Use generated account files and recorded dispatches only. Keep the recovery copy separate. Do not change Files or Settings on main.

## Done when

- [ ] Compare a delayed notification using the cached reading and an explicit read at dispatch. Exercise off, rapid off and on, a missing row and an unchanged row. Record the calls and revisions without executing file actions.
- [ ] Keep results for edits already sent and retire waiting edits when the reading is uncertain. Check two windows and the separate recovery path. Give a small replay and state what remains after the final read.
