---
id: T1206
title: Files — Check access to Home when saving the first window fails
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:48Z
parent: T856
---

## Goal

A person may need Files to make room in a full Home. T1203 checked transfers and T1205 covers Close. Check what the person can still reach when Files cannot save the first window.

Use generated data and a bounded SQLite fixture. Compare a full database with a writer holding a lock. Identify an existing way back if there is one. Do not choose a new recovery policy or change a screen.

## Done when

- [x] Follow a fresh Activate, a saved key and a request for a specific folder through the real Files startup controller. Record what opens, what remains on disk and whether other work survives.
- [x] Restore writes and try an explicit launch again. Check that an abandoned request cannot run on its own. Give a replay, the smallest remedy if needed and any decision that belongs to the owner.

## Log

- 2026-12-24T03:44Z started
- 2026-12-24T03:44Z Replaying first launch and cold database initialization at f2de64562 plus the T1205 candidate. A second SQLite writer or a page limit affects only a generated database. I will separate inability to initialize the database from a refused first window insert.
- 2026-12-24T03:46Z Fourteen warm-session checks passed against the fixed T1205 startup source. SQLite refused the first insert with BUSY (5) and FULL (13) despite a valid Home or Work listing. The initial placeholder dismissed or the windowless start stayed empty. A held Save and transfer survived.
  - A supplied key opened Work without an insert. Returning to Home threw BUSY under contention, but fit in existing pages under the page limit. The normal startup in main.tsx supplies no saved key.
- 2026-12-24T03:46Z Cold startup has a separate failure point. openFilesDb opened the existing WAL even while another connection held its writer lock. The FilesWindows constructor then issued BEGIN IMMEDIATE and failed before registering Activate, even on current schema v4. A one-page cap on an empty database likewise stopped initialization and rolled back without a partial schema. A clean v4 database at its three-page cap still fit a short first row.
- 2026-12-24T03:47Z All 19 macOS controller checks reproduced the expected boundaries. No new mount, insert or changed row appeared during 65 ms after restoring writes. Another explicit Activate opened Home even after a failed Work request. Requesting Work again opened it. Cold failures needed a new session. The ordinary entry point supplies no restore key.
  - Replay with bash build/t1206/replay. A read-only schema check on current v4 could avoid one startup lock, but would not fix the first insert. A temporary browser using the existing controller in memory needs an owner decision on non-resumable windows and what happens after recovery.
- 2026-12-24T03:47Z checked: Follow a fresh Activate, a saved key and a request for a specific folder through the real Files startup controller. Record what opens, what remains on disk and whether other work survives.
- 2026-12-24T03:47Z checked: Restore writes and try an explicit launch again. Check that an abandoned request cannot run on its own. Give a replay, the smallest remedy if needed and any decision that belongs to the owner.
- 2026-12-24T03:47Z blocked: Awaiting Apps review of the two failure paths and any decision about temporary window state.
- 2026-12-24T03:48Z Coordinator repeated all 19 scenarios on macOS with real SQLite and a controlled launch host. A busy writer prevents even a current database from initializing the browser. A fresh window can also fail at the first insert after initialization.
  - New launches worked after writes resumed. Existing stored windows were unchanged. T1207 asks about offering a temporary window. T1208 checks feasibility in isolation.
- 2026-12-24T03:48Z done

## Result

Verified a blocked launch during startup and another after the folder was already readable. A fresh request worked when the lock or page limit was removed. The old request never restarted.

This was a database limit in a generated account. A volume out of space can also prevent other operations. T1207 and T1208 cover the proposed recovery.
