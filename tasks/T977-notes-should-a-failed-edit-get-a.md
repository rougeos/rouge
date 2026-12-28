---
id: T977
title: Notes — Should a failed edit get a separate recovery copy?
status: done
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:35Z
parent: T496
---

## Goal

Notes normally saves each edit in its own database. If a write fails, the current draft lives only in the open editor. In T974 we could protect an ordinary Close and Quit, but a forced end reopened the last saved text without the most recent edit.

Decide whether to add a second place for unsaved text inside private app data. The ordinary close protection can continue separately.

## Choice

If the Notes database refuses a write, should Notes try to save the unsaved edit in a separate private recovery file?

I recommend trying only after a failed write. If it works, the next launch can offer to recover the text without changing a newer version. Remove that copy after a successful save or an explicit discard.

This can help when the database is locked. A full or unavailable disk can still defeat both writes. A second copy also means extra private text that may outlive the note in a backup.

Either way, an ordinary Quit should warn while work remains unsaved.

1. Try a private recovery copy after a failed write.
2. Keep the unsaved edit in memory and warn before closing.

Lean: 1

## Answer

- 2026-12-26T09:59Z wrote: The entire app is going to be designed around being reactive around a SQLite DB, I'm not sure we should heavily plan around db failures for now (literally nothing will work if the db doesn't work).

## Done when

- [x] Record the decision and its limits. If recovery storage is wanted, design the lifecycle and review its privacy and failure cases before implementing it.

## Log

- 2026-12-23T18:55Z started
- 2026-12-23T18:55Z asked: If the Notes database refuses a write, should Notes try to save the unsaved edit in a separate private recovery file? I recommend trying only after a failed write. If it works, the next launch can offer to recover the text without changing a newer version. Remove that copy after a successful save or an explicit discard. This can help when the database is locked. A full or unavailable disk can still defeat both writes. A second copy also means extra private text that may outlive the note in a backup. Either way, an ordinary Quit should warn while work remains unsaved. (1: Try a private recovery copy after a failed write.; 2: Keep the unsaved edit in memory and warn before closing.)
- 2026-12-26T09:59Z answered: The entire app is going to be designed around being reactive around a SQLite DB, I'm not sure we should heavily plan around db failures for now (literally nothing will work if the db doesn't work).
- 2026-12-26T12:34Z D543 defers a second private copy. Keep the rejected edit in memory and protect ordinary close. An unexpected exit can still lose unsaved text.
- 2026-12-26T12:34Z checked: Record the decision and its limits. If recovery storage is wanted, design the lifecycle and review its privacy and failure cases before implementing it.
- 2026-12-26T12:35Z done

## Result

D543 defers another private copy. Keep rejected text in memory and protect ordinary close. An unexpected exit can still lose that text.
