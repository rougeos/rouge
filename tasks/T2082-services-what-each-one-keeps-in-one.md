---
id: T2082
title: Services: what each one keeps, in one table for the owner
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-29T20:13Z
parent: T1868
---

## Goal

The owner can read, in one table, what each of the computer's own services does and what it keeps, and say whether small files are right for them.

The owner, 2026-12-27, on choice 4 of T1868 ("The computer's own services keep small files, as today, and no database"): "What services are these? Will need review."

The table goes to the desktop's coordinator, who puts it to the owner with the rest of T1868.

## Thread

- 2026-12-29T20:07Z agent: You asked which services these are (T1868). The full table is read against the system's source now; you decided this morning, so nothing is asked of you. It has what the short list did not:
  - **Accounts** also keep a history of the last changes to each password and key, with who made them, and what an administrator needs to give somebody a new password.
  - **Wi-Fi and Bluetooth** also note which account saved a network or paired a device, as only that person or an administrator may forget it.
  - **External disks** note who has what open, until the next restart. The **memory guard** notes which apps it paused, the same way.
  - **Accounts** and **development containers** are the two of our own with no limit on their size.
  - **The desktop itself** is no service and is not in the table. It keeps your choices (look, wallpaper, keyboard, screen, network, screen reader) in one small file each in your own folder, and what you arranged and your notifications in two databases there.

## Done when

- [x] Each service of the computer's own is in the table: what it does, what it keeps, in which file, how large at most, as which user it runs, who may change it, and whether it goes into a backup
- [x] Read by the coordinator against the source, and with the desktop's coordinator

## Log

- 2026-12-27T14:01Z started
- 2026-12-27T14:04Z The page stands at build/t2082/services.md (main checkout's build folder): two tables (computer's, person's), when a database would be better, what protects a file today, recommendation, and a table for engineers. Read from source; nothing built or run. Waiting for the coordinator's read.
- 2026-12-29T19:22Z The missing services are added to the owner's table, with the day and commit it was read on; it waits for the coordinator's reading.
- 2026-12-29T20:06Z Every row of the table read against the next build's source: wrong cells corrected, missing services added, wording made plainer. Nothing run; it waits for the coordinator's reading.
- 2026-12-29T20:06Z checked: Each service of the computer's own is in the table: what it does, what it keeps, in which file, how large at most, as which user it runs, who may change it, and whether it goes into a backup
- 2026-12-29T20:06Z The table is read by the coordinator and with the desktop's coordinator, who puts it to the owner with the rest of T1868.
- 2026-12-29T20:13Z checked: Read by the coordinator against the source, and with the desktop's coordinator
- 2026-12-29T20:13Z done

## Result

The table is a page of the base's documentation now: os/docs/what-services-keep.md, linked from D281.
The owner answered the question itself on 2026-12-29: small files, no database (D281). Whoever adds a service adds its row there.
