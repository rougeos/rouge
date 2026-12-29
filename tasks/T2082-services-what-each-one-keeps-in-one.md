---
id: T2082
title: Services: what each one keeps, in one table for the owner
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-29T19:22Z
parent: T1868
---

## Goal

The owner can read, in one table, what each of the computer's own services does and what it keeps, and say whether small files are right for them.

The owner, 2026-12-27, on choice 4 of T1868 ("The computer's own services keep small files, as today, and no database"): "What services are these? Will need review."

The table goes to the desktop's coordinator, who puts it to the owner with the rest of T1868.

## Done when

- [ ] Each service of the computer's own is in the table: what it does, what it keeps, in which file, how large at most, as which user it runs, who may change it, and whether it goes into a backup
- [ ] Read by the coordinator against the source, and with the desktop's coordinator

## Log

- 2026-12-27T14:01Z started
- 2026-12-27T14:04Z The page stands at build/t2082/services.md (main checkout's build folder): two tables (computer's, person's), when a database would be better, what protects a file today, recommendation, and a table for engineers. Read from source; nothing built or run. Waiting for the coordinator's read.
- 2026-12-29T19:22Z The missing services are added to the owner's table, with the day and commit it was read on; it waits for the coordinator's reading.
