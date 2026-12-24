---
id: T1369
title: Task Manager — Compare the running totals with the desktop’s new launch records
status: done
owner: Task Manager agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:45Z
parent: T506
---

## Goal

Kit now exposes the starts and exits it observes in T662. Task Manager shows totals from a separate reading (T880). Check when a total can outlive all of its launches or a new launch can show beside an old total.

Exercise the existing controller and the published read-only Kit interfaces with generated readings. Keep the choices in T1148 open. Do not call any action or attach to a running session.

## Done when

- [x] Cover two launches of one app, exit and restart between readings, an ending launch, loss of either reader and an unchanged aggregate. Record what each reader can prove and where it has no evidence.
- [x] Give Kit T1151 a minimal example and a recommendation for keeping a future choice tied to the launches the person saw. Keep the sample design and the live application unchanged.

## Log

- 2026-12-24T09:41Z started
- 2026-12-24T09:42Z Task Manager consumes apps.running and names only. Kit samples app.slice once per second and suppresses identical totals. The separate apps.runs helper can emit changed launch IDs up to ten times a second, and endings need not leave exit records.
  - The replay will mount the unmodified controller beside the read-only launch observer. Generated unit files and helper messages will be advanced independently.
- 2026-12-24T09:43Z The mounted controller still showed the old 100 MiB for A and B beside launch records A and C. At the next poll it read 76 MiB and CPU was unknown until the new baseline. Both launches then exited and 76 MiB remained until the next poll.
  - With one CPU counter unavailable, replacing one launch with another at the same memory size produced two full polls and no new total. Kit also accepted a generated shell-prefixed scope in the desktop example but the aggregate worker skipped that name. Checking the distinction from ordinary app names.
- 2026-12-24T09:44Z At the same 100 MiB, a replacement launch with valid counters produced no aggregate notification on its first sample. The next sample reported idle CPU. Both available and missing CPU examples passed twice, with 26 identical observations from 18 polls.
  - T1151 should keep the selected start IDs and check only those at delivery. If A and B become A and C, B is gone and C was never chosen. A single app ID, the same count and the same total cannot prove otherwise. T1148 remains open.
  - The existing controller test and generated comparison pass with bash build/t1369/replay. The report separates ordinary ordering from the diagnostic shell-scope name case. No native session, process action or visual design was exercised.
- 2026-12-24T09:44Z checked: Cover two launches of one app, exit and restart between readings, an ending launch, loss of either reader and an unchanged aggregate. Record what each reader can prove and where it has no evidence.
- 2026-12-24T09:44Z checked: Give Kit T1151 a minimal example and a recommendation for keeping a future choice tied to the launches the person saw. Keep the sample design and the live application unchanged.
- 2026-12-24T09:45Z I reproduced all 26 observations byte for byte. T1151 has the launch replacement example and T1371 covers the difference between the two name readers. No real launch was affected.
- 2026-12-24T09:45Z done
