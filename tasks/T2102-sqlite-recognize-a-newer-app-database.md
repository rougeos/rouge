---
id: T2102
title: SQLite — Recognize a newer app database before changing journal mode
status: done
owner: t2063-state-room
area: kit
created: 2026-12-27
updated: 2026-12-27T18:41Z
parent: T2099
---

## Goal

Files v7 must explain an incompatible database and leave it alone after rollback (D259). T2099 found that opening a generated version 8 database in DELETE mode with LiveDb.open changed its journal mode to WAL and its bytes before the app could reject it. Its schema and rows stayed intact. Two version 8 WAL cases stayed byte-identical.

Provide a supported way to detect a newer version before persistent setup changes. Files still checks the version under the writer lock. Keep this separate from a missing, busy or damaged file.

## Done when

- [x] Reproduce with a closed, generated SQLite database with user_version 8 and journal_mode DELETE, then with WAL. An app supporting up to 7 can refuse it without changing the saved file.
- [x] Show how Files identifies a newer version without parsing an error message. Confirm an ordinary supported open and an unrelated error still work. Tell Apps what to use.

## Log

- 2026-12-27T15:32Z assigned: t2063-state-room
- 2026-12-27T15:40Z started
- 2026-12-27T15:40Z Plan sent to kit-coordinator. Tried on macOS with node:sqlite 26: a read-only connection leaves -shm behind; a read-write one on a database with a -wal left checkpoints it into the file at close. DELETE mode, and WAL with no -wal, are left as they were.
- 2026-12-27T15:57Z Tried first: with SQLite's no-checkpoint-on-close switch (set by our native module), a database read with a log left behind keeps the file and its log byte for byte, the version in the log alone read right; without the switch both change. Code, page and tests are on kit/t2102-newer-database; a hosted check is running.
- 2026-12-27T16:04Z Hosted check: 80 of 80 live-query tests with the native module, none skipped, types clean. With the switch taken out, the two left-log cases fail. Full kit run started on the branch.
- 2026-12-27T16:35Z Kit run 52134761661 on c407b4445: every job that counts passed (arm64, macOS, both compositor jobs); x86_64 build still running and not decisive. For Apps, once on main: LiveDb.open(path, { newestVersion: 7 }) answers the LiveDb or { reason: "newer", found, newest }; test with 'reason' in the answer. Keep Files' recheck inside its write transaction.
- 2026-12-27T16:35Z checked: Reproduce with a closed, generated SQLite database with user_version 8 and journal_mode DELETE, then with WAL. An app supporting up to 7 can refuse it without changing the saved file.
- 2026-12-27T16:35Z checked: Show how Files identifies a newer version without parsing an error message. Confirm an ordinary supported open and an unrelated error still work. Tell Apps what to use.
- 2026-12-27T18:41Z done

## Result

On main with 993d12960. An app gives newestVersion when it opens its database, and a newer one is refused and left as it was. The whole run 52149312574 was read job by job on both processor types and macOS.
