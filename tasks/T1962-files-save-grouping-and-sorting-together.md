---
id: T1962
title: Files — Save grouping and sorting together through a restart
status: done
owner: Files preferences agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:22Z
parent: T1957
---

## Goal

Extend the private Files trials in T1929 and T1957. Check whether two windows can save independent choices without losing a newer change in the other window. Use generated folders and a temporary SQLite database. Leave the storage design and visible controls open.

## Done when

- [x] Use two windows and a new process to check the order and groups on a restored visit and on a fresh visit. Include the Applications preset, an explicit None and a reset.
- [x] Interrupt a write between the visit and the saved preference. Verify that both changes roll back, that stale callbacks cannot overwrite a newer visit and that the next edit succeeds.

## Log

- 2026-12-27T05:17Z started: Combine the two earlier models in a private SQLite trial. Check interrupted saves as well as restart.
- 2026-12-27T05:19Z Using the current FilesWindows and LiveDb in a generated database. Files already saves direction. The trial adds the proven location and grouping separately, then writes one preference in the same transaction.
  - Each process closes the database before the next opens it. A SQLite trigger will reject a save after the visit has changed inside the transaction.
- 2026-12-27T05:20Z All three successive processes passed with generated data. A kept None A–Z, B kept Status Z–A and fresh C saw None Z–A. After reopening SQLite the same visits returned and a fresh visit saw both saved choices.
  - Changing only Group By from A kept B’s saved Z–A. Returning to Status cleared the override. An explicit None survived a second restart. A renamed directory kept its order and its replacement started A–Z.
- 2026-12-27T05:20Z SQLite rejected the sort reset before removing the preference and rejected the grouping change after inserting it. Both errors reached the caller. The live view, stored visit and preference stayed unchanged with zero publishes or callbacks.
  - Both retries worked. A delayed grouping callback after leaving and returning was refused, as was an edit after replacement. This checked statement failures, not a power cut or full disk.
- 2026-12-27T05:21Z Run bash build/t1962/replay. The recording and limits are in build/t1962/result.log and README.md. The three Node phases took 226.8, 20.5 and 20.2 ms. Peak Node memory was 97,248 KiB.
  - This used actual Files window bindings with private grouping tables. The launcher, navigation and production schema remain outside the trial.
- 2026-12-27T05:22Z I read the write and subscription paths and repeated all three processes using the current Files bindings. New visits combined None and Z–A. The original two reopened as None with A–Z and Status with Z–A. Both injected failures left the prior state unchanged with zero notifications. The peak Node process used about 95 MiB.
  - The grouping tables and status list were private to this trial. Concurrent writers, abrupt power loss, migration and the installed UI remain untested.
- 2026-12-27T05:22Z checked: Use two windows and a new process to check the order and groups on a restored visit and on a fresh visit. Include the Applications preset, an explicit None and a reset.
- 2026-12-27T05:22Z checked: Interrupt a write between the visit and the saved preference. Verify that both changes roll back, that stale callbacks cannot overwrite a newer visit and that the next edit succeeds.
- 2026-12-27T05:22Z done

## Result

The trial saved each changed field and its window visit in one SQLite transaction. Across three processes, restored visits kept their own choices and fresh visits read both saved fields. Two rejected writes rolled back and both retries succeeded. Production work remains in T1957.
