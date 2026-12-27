---
id: T2102
title: SQLite — Recognize a newer app database before changing journal mode
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T15:00Z
parent: T2099
---

## Goal

Files v7 must explain an incompatible database and leave it alone after rollback (D259). T2099 found that opening a generated version 8 database in DELETE mode with LiveDb.open changed its journal mode to WAL and its bytes before the app could reject it. Its schema and rows stayed intact. Two version 8 WAL cases stayed byte-identical.

Provide a supported way to detect a newer version before persistent setup changes. Files still checks the version under the writer lock. Keep this separate from a missing, busy or damaged file.

## Done when

- [ ] Reproduce with a closed, generated SQLite database with user_version 8 and journal_mode DELETE, then with WAL. An app supporting up to 7 can refuse it without changing the saved file.
- [ ] Show how Files identifies a newer version without parsing an error message. Confirm an ordinary supported open and an unrelated error still work. Tell Apps what to use.
