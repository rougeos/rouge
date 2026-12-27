---
id: T1403
title: Files — Share a full reading of dates and sizes without delaying visible rows
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:53Z
parent: T1130
---

## Goal

T1399 measured a 177 ms wait for newly visible rows when every entry already had a request. Short rounds reduced the wait to less than a millisecond. T1400 keeps one read active in a folder.

Give two browsers a way to obtain all the detail from one listing in short rounds when needed. A person who leaves or changes the sort should not have to wait for an old request. Preserve the quick path for visible entries. Leave the choice of order and layout in T1133.

## Done when

- [x] Compare a real 12,000-entry reading with the direct result. Count calls when two readers join, when one stops and when all leave. Check the last visible rows during a scan, an edited file, an unknown size and a replaced listing.
- [x] Try the smallest reusable change, keeping the normal listing and watchers shared. Review its cost and cancel behavior before adding production code. If it belongs in a caller, record the finding and keep it in a private trial.

## Log

- 2026-12-24T10:45Z started
- 2026-12-24T10:45Z Starting with a caller that shares the work for one listing, releases each 24-row request before asking for more, and stops when the last reader leaves. Testing a text edit after its observer has gone, including the case where a directory refresh finishes before the next lookup returns.
- 2026-12-24T10:46Z Reproduced a stale answer from the caller alone. At lookup 6,001 I edited earlier row 2,284 from 0 to 4,444 bytes and let the real watch refresh complete before replying. The listing stayed identical and neither reader learned of the edit. Both got 0.
  - Privately observing the same cache invalidation corrected the named row with one extra lookup. Restarting the scan cost 6,024 extra lookups. Replacing the file retired both readers at 6,001.
- 2026-12-24T10:50Z Five shared 12,000-row trials finished in 169.94 ms median. The last visible 24 requested at lookup 25 arrived by lookup 72, median 0.70 ms. Only 24 scan observers were active. Joining partway still took 12,000 reads. One departure kept the other reader, both departing stopped at 6,001 with zero deliveries.
  - A private invalidation tap alone missed a failed watcher. A final validity check caught that case and an edit after scanning but before use. An unreported hard-link edit still escaped detection.
  - With an immediate stop and one retry, repeated edits of the active row withheld both attempts after 4,570 lookups. Repeated earlier edits likewise stopped after 12,002. A quiet second attempt completed. A blind restart has no completion bound.
  - Recommend sharing short groups in the caller. The existing watcher would need to signal invalidation and loss of continuity through the lifetime of the result. The private trial adds no production API.
- 2026-12-24T10:50Z checked: Compare a real 12,000-entry reading with the direct result. Count calls when two readers join, when one stops and when all leave. Check the last visible rows during a scan, an edited file, an unknown size and a replaced listing.
- 2026-12-24T10:50Z checked: Try the smallest reusable change, keeping the normal listing and watchers shared. Review its cost and cancel behavior before adding production code. If it belongs in a caller, record the finding and keep it in a private trial.
- 2026-12-24T10:53Z My replay on 4884316f4 reproduced the earlier change from zero to 4,444 bytes. One named repeat corrected the next edit with 12,001 calls. Starting over took 18,024. In the repeated interruption trial neither reader received an answer after 12,002 calls.
- 2026-12-24T10:53Z done

## Result

Two readers shared one scan of 12,000 files. Visible entries arrived within a millisecond on the warm trial. An edit after a group completed could make its size stale. Recorded the limits for T1133 and left the trial private.
