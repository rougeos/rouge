---
id: T2148
title: Software — Connect the catalog reader to the shared index writer
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:31Z
parent: T2069
---

## Goal

Replace the private publication code in T2106 with the T2142 writer. Give the importer ownership of a single read from its start until publication and keep the last complete catalog through interruption.

Use generated input and private scratch only. T2069 still checks the packaged app.

## Done when

- [x] Two readers agree through a canceled import, a truncated stream, a write failure and a complete import. A complete empty catalog clears only its own key.
- [x] With the same source key retired and reused, an old answer cannot publish or cancel the new import. Supply a replay, the small integration change and remaining installed checks.

## Log

- 2026-12-27T17:23Z started
- 2026-12-27T17:24Z The existing T2070 macOS helper matches T2106’s recorded binary. I will use it with generated gzip streams, T2142’s shared writer and two search views. The importer will compare the active request by identity as well as checking the current source.
- 2026-12-27T17:27Z The private draft connects each validated read to the unchanged T2142 publication transaction. It retires by request identity on cancellation and invalidation. I am checking delayed completion, cancellation and cleanup independently against repeated keys.
- 2026-12-27T17:28Z The Mac helper stopped after cancellation at 128 provisional records. The truncated stream ended with 3,430 records and no final count. Both searches kept their three matches in those cases and on a forced failure of the second insert.
  - A complete replacement gave each reader four matches with one update. A complete empty result left only the other catalog. A separate connection checked all stored rows.
- 2026-12-27T17:28Z checked: Two readers agree through a canceled import, a truncated stream, a write failure and a complete import. A complete empty catalog clears only its own key.
- 2026-12-27T17:29Z A delayed native answer stayed retired even as the same key returned. Breaking cancellation, cleanup or answer ownership separately made the replay fail at the corresponding assertion.
  - I moved this case into the private index test and added delivery after a newer commit. The extended run deferred for elevated memory pressure.
- 2026-12-27T17:30Z I ran the updated draft when pressure returned to normal. All 21 index tests passed, including the same-key case. The helper stopped after cancellation, both complete imports gave each search reader one update, and an old completion after the commit left the new rows intact.
  - All three controls failed in the intended way. The private log is in build/t2148/verified.log.
- 2026-12-27T17:30Z The extended replay passed 21 index tests, focused TypeScript, ten native reads and all three negative controls. Both readers ignored an old reply during the replacement and another after commit. The second connection saw no changes from either reply.
  - Replay with python3 -I -B -S build/t2148/replay.py. The combined patch and integration notes are in build/t2148. Retire on invalidation before the same key can return.
  - Generated data and a local Mac helper only. T2069 still needs signed Linux checks, real open input identity, completion tracking across restarts and child collection on exit.
- 2026-12-27T17:30Z checked: With the same source key retired and reused, an old answer cannot publish or cancel the new import. Supply a replay, the small integration change and remaining installed checks.
- 2026-12-27T17:31Z done

## Result

The Mac catalog reader and the shared writer worked together on generated input. All 21 index checks passed. An old request could neither publish nor cancel its replacement, even with the same source key.

The installed import still needs a real open file check, restart tracking and reader cleanup on both Linux targets under T2069.
