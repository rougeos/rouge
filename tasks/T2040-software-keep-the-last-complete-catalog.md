---
id: T2040
title: Software — Keep the last complete catalog through a failed commit and restart
status: done
owner: apps-catalog-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T12:05Z
parent: T892
---

## Goal

The private T2030 replacement trial relied on a successful outer metadata commit and a trusted request order. Check what Software can safely publish after a failure or restart with two readers and delayed results from an older job.

Use generated data and the current search reader. Keep an unrelated source available and respect its origin. Keep this independent of the catalog reader choice in T1003.

## Done when

- [x] Interrupt the replacement transaction before and after commit in isolated processes. Check what the database and both readers can see, including a superseded request and a previous session.
- [x] Compare the smallest safe way to recover and order work with the existing T2030 method. Report the replay, retained data and constraints for the importer. Leave installation and the service alone.

## Log

- 2026-12-27T11:58Z started: Tracing the T2030 writer and both search readers before testing isolated restarts.
- 2026-12-27T11:59Z T2030 spends each request inside the transaction that publishes it. A failed outer commit could restore that request along with the earlier listings.
  - I will compare it with one shared publisher that consumes a request in memory before writing. Only complete listings need to survive a relaunch.
- 2026-12-27T12:02Z A deferred SQLite constraint failed at the outer commit after all 26 replacement builds were staged. Both methods restored every original row. Both readers kept pages of 24 and 2 with no updates.
  - T2030 left one pending request and accepted its ticket again. A session-only request was already spent. A fresh request changed each page once.
- 2026-12-27T12:02Z Four writer processes stopped immediately before commit or just after it returned, before LiveDb notified either reader.
  - After a stop before commit, new processes found C32 intact. After a stop following commit, they found the complete C34. Both kept 32 rows under four keys.
  - T2030 accepted an outstanding C33 ticket after restart. A new session rejected it even with the same counter and key. I will also check a change away and back while an older result waits.
- 2026-12-27T12:03Z A stronger test exposed a gap in my first trial. A delayed result passed a final key check when the source changed from S2 to S25 and back to S2 at C34.
  - I will retire outstanding requests as soon as the shared inventory loses or changes the expected key.
- 2026-12-27T12:04Z The publisher now observes source changes. A late conflicting List, a supplier mismatch and a change away and back all retired pending work. Both readers kept the peer available under S3.
  - Older replies before and after the newest success and after a failed commit changed no rows or queries. Only a fresh selection named S25 after that source took over.
- 2026-12-27T12:04Z checked: Interrupt the replacement transaction before and after commit in isolated processes. Check what the database and both readers can see, including a superseded request and a previous session.
- 2026-12-27T12:04Z Run python3 -B build/t2040/replay from the checkout root. Two runs matched across 51 observations each in 12 sequential processes. Private notes are in build/t2040/README.md.
  - The closed databases used 36,864 bytes with T2030 and 32,768 bytes with session requests. All eight ordinary closes passed integrity checks.
  - For one publisher, order at dispatch, consume before writing and begin each launch empty. Recheck source identity and completeness separately. Independent writers need coordination.
  - This tested generated rows and process exits. Power loss, the installed service, installation and the T1003 reader choice were outside this check.
- 2026-12-27T12:04Z checked: Compare the smallest safe way to recover and order work with the existing T2030 method. Report the replay, retained data and constraints for the importer. Leave installation and the service alone.
- 2026-12-27T12:05Z I reviewed the publisher and reran the twelve processes. A rejected outer commit restored all rows and both readers stayed still. The old trial accepted the failed request again. The session trial refused both that reply and a stale reply from the previous process.
  - After an interrupted commit the readers saw the complete catalog for their confirmed source or the unrelated source alone. An intermediate source change must invalidate the request even if the original value returns.
- 2026-12-27T12:05Z done

## Result

Keep completed catalogs in SQLite. With one publisher, give requests an order when work starts and consume each request before writing. Discard outstanding work on a change of source or restart. The trial kept 32 rows under four keys through four deliberate process interruptions.

Generated listings and two current search readers covered process restart. The importer still needs to establish that the catalog is complete and comes from the current source. Multiple writers and power loss were outside this trial.
