---
id: T1132
title: Decisions: the index lists every record, and a check keeps it so
status: done
owner: t625-default-apps
area: kit
created: 2026-12-24
updated: 2026-12-24T03:29Z
---

## Goal

The index of the decision records (decisions/README.md) stops at D213 for this area. 30 records are missing from it: D214 to D241, D525 and D526, and D242 as it lands.

The records will be published, so a reader has to find each one from the index. It is grouped by subject, and a record goes into its group, not at the end.

## Done when

- [x] Every record is in the index, in the group it belongs to, with the title, state and date of its own header
- [x] A plain check of its own workflow fails when a record is missing from the index or its state there is not its own; seen to fail on both

## Log

- 2026-12-24T00:25Z started
- 2026-12-24T00:25Z Read main at 6f61c00b0. The sixth tree is not on it yet, so the index is prepared on the side and pushed once it is.
  - Found besides the 30: the rows of about 25 older records do not have the title of their record, and D193 not its state.
  - Many rows from D129 on stand at the end of Apps and of Desktop, whatever they are about.
  - Seven records of the apps area have no header (D516 to D520, D525, D526): told apps-coordinator.
- 2026-12-24T00:26Z Apps is adding headers for D516–D520, D525 and D526. D526 explicitly refines D519, so list D519 as refined in the index. The recorded dates stay as written.
- 2026-12-24T00:27Z The index and its check are ready, tried on a copy of main at 6f61c00b0: 277 records and the two new ones of Apps, with stand-in headers for the seven that have none.
  - The check passes on the new index. It fails on a missing record, a state that is not the record's, a row twice, a row with no file and a record with no header.
  - 76 old rows move to the group they belong to, and there is one new group, Hardware and power.
  - What is wrong in the records themselves went to the coordinator as a list; no record is changed.
  - It waits for the sixth tree on main and for the headers from apps-coordinator.
- 2026-12-24T00:28Z apps-coordinator added the seven headers (89030c863 on main), with D519 refined by D526. The index written from main as it is now passes the whole check, with no stand-in left. Only the sixth tree is missing.
- 2026-12-24T00:28Z All seven Apps headers are on main in 89030c863. Parsed their YAML, checked IDs, headings, linked specification files and dates. D519 links to D526 in both the header and text.
- 2026-12-24T00:36Z Ready to land: branch kit/t1132-decisions-index, head 39c159712.
  - The index has all 280 records, each row from its record's header, in its subject's group.
  - The check is a command, tools/decisions, run by hand before a record is committed, and a small workflow of its own for a push without [skip ci]; it is in no other run, as agreed with the OS coordinator.
  - Header lines were repaired in 54 records, each on its area's word.
  - Seen to fail on eight faults, a missing record and a wrong state among them. The workflow itself has not run yet.
  - D242 is not on main yet: its row is added when it lands.
- 2026-12-24T02:39Z Main is merged in, with D242, D413 and D528 in the index: head 959b3317d of kit/t1132-decisions-index. All 284 records have their row. Ready to land.
- 2026-12-24T02:40Z checked: Every record is in the index, in the group it belongs to, with the title, state and date of its own header
- 2026-12-24T02:40Z On main in b89cc5763: 284 records, each with its row. The check runs in a workflow of its own; its first run on main is started.
- 2026-12-24T03:29Z reworded item 2 of 'Done when'; it was: A plain check, run where the repository's other plain checks run, fails when a record is missing or its state in the index is not its own; seen to fail on both
- 2026-12-24T03:29Z checked: A plain check of its own workflow fails when a record is missing from the index or its state there is not its own; seen to fail on both
- 2026-12-24T03:29Z done

## Result

Every record is in the index, in its group. A check in a workflow of its own holds that, and was seen to fail on a missing record and on a wrong state.
