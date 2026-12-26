---
id: T1282
title: Sign-out — Check the first listing of a new batch after the old entry closes
status: done
owner: t1257-work-line
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
parent: T1257
---

## Goal

T1280 replayed the Files queue with the worker in 44be56b68 and a controlled service. A new batch can be absent from the desktop list for much longer than the initial 100 ms. Local Quit still works.

First copy starts at 0 ms. Its entry arrives near 100 ms. Finish it at 160 ms. Start a separate copy at about 200 ms. The first entry has gone, and the new one is requested only around 1,100 ms. A second copy lasting 445 ms had no entry. This affects Files and could also affect a failed save in Notes.

## Done when

- [x] Distinguish a text refresh on a live entry from the first listing of new work after a clear. Check whether the one-second service limit should apply across the break and document the actual guarantee for apps.
- [x] If the timing changes, verify a new batch with the same text and one with a different count. Keep rapid short saves cheap and local Quit immediate. Coordinate the sign-out case with OS T859.

## Log

- 2026-12-24T06:31Z OS confirmed the base has no equivalent one-second limit on new requests. OS T859 will include a second batch starting just after the first. The list decides whether to ask. The app still receives the normal session end.
- 2026-12-24T06:33Z started
- 2026-12-24T06:33Z assigned: t1257-work-line
- 2026-12-24T06:33Z The one-second limit is for a new text of a line that is there. It should not hold back the first line of new work: that one is what a sign-out asks about. The repair goes that way: the first line comes 100 ms after the work began, whatever came before it.
  - OS has confirmed that the login service has no limit of its own there.
- 2026-12-24T06:34Z Fix and check pushed on kit/t1282-first-line; jobs gh-51527784366 (arm64, with the old condition put back) and gh-51527808604 (x86_64).
- 2026-12-24T06:44Z Result at 3f949cfcb (kit/t1282-first-line, from kit/joint-h0 a52f4ea76): a second batch begun 40 ms after the first is listed at 101 ms, same text or other, on arm64 and x86_64 (lifetime.py 67 pass, 0 fail). With the old condition put back it is asked for at 955 ms and line.next fails (gh-51527784366, gh-51527808604).
- 2026-12-24T06:46Z Accepted at 3f949cfcb and in the next tree (4fe4851ce). Read by the coordinator, and replayed by the apps side in Files: 102 ms instead of 898. It closes when the tree is on main.
- 2026-12-24T07:44Z done
- 2026-12-24T07:44Z checked: Distinguish a text refresh on a live entry from the first listing of new work after a clear. Check whether the one-second service limit should apply across the break and document the actual guarantee for apps.
- 2026-12-24T07:44Z checked: If the timing changes, verify a new batch with the same text and one with a different count. Keep rapid short saves cheap and local Quit immediate. Coordinate the sign-out case with OS T859.

## Result

On main in 2bd5e56e9; kit run 51534947132 and desktop run 51534951840, read job by job.
