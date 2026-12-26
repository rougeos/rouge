---
id: T1202
title: Notes — Keep a draft when the library runs out of space
status: done
owner: Apps notes agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:32Z
parent: T496
---

## Goal

An account can reject a write while free space is still visible. T617 usually restores space within seconds. Check that a real SQLite capacity error leaves both the saved note and the latest draft recoverable.

Use generated data and limit only a disposable database. Keep the question of recovery after a forced exit with T977.

## Done when

- [x] Reproduce a capacity error on the Notes controller with a real SQLite limit. Check the saved text, draft, same-turn Quit protection and the public summary.
- [x] Lift the limit, retry the latest edit and reopen. Report any loss or duplicate and provide a repeatable check for review.

## Log

- 2026-12-24T03:28Z started
- 2026-12-24T03:28Z The T978 controller keeps rejected text in the mounted editor and calls the optional draft reporter before rendering. Its existing check covers refused edits. I will hold max_page_count at the generated library’s current size, observe actual SQLite errors and read the stored row through a separate connection.
- 2026-12-24T03:30Z At a six-page SQLite limit, all nine oversized updates returned SQLITE_FULL (13). One editor in English and two in Kit’s pseudo-language kept the latest title and body at revision 2. An independent read-only connection still saw the complete prior text and selection at revision 2.
  - In each case a Quit callback invoked twice in the same turn saw the count before the next render and raised only one question per count. No text or database detail appeared in the public summary. This uses the opt-in T978 tracker, not the app window.
- 2026-12-24T03:30Z checked: Reproduce a capacity error on the Notes controller with a real SQLite limit. Check the saved text, draft, same-turn Quit protection and the public summary.
- 2026-12-24T03:30Z The two full runs produced identical results. After increasing max_page_count from 6 to 134, the old Retry callback did no write. One current Retry per draft changed one row. A new process reopened each database with every original ID and selection, the newest complete text and preview, one row per library, revision 3 and clean integrity checks.
  - Replay with bash build/t1202/replay. Notes on this branch does not yet supply the reporter from its window. Keep the editor mounted through recovery. This check covers SQLite capacity, separate from system storage relief and forced exit.
- 2026-12-24T03:30Z checked: Lift the limit, retry the latest edit and reopen. Report any loss or duplicate and provide a repeatable check for review.
- 2026-12-24T03:30Z blocked: Waiting for Apps review of the bounded controller replay. Live window integration remains part of T496 and forced-exit recovery remains with T977.
- 2026-12-24T03:32Z Independently replayed a07196991. The output matched both earlier runs byte for byte. All three notes reopened at revision 3, with the latest text and the original selection. Each integrity check passed.
- 2026-12-24T03:32Z done

## Result

Nine real SQLite capacity errors left prior text intact and the latest draft available. Same-turn Quit exposed only a localized count. After space was available again, each current Retry saved one draft exactly once. A stale Retry did nothing. Fresh readers verified the content and selection.

This covers the controller at a07196991. T496 and T978 still need the live window connection. T977 covers forced exit.
