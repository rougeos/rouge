---
id: T1884
title: Files — Measure thumbnail work retained after closing a listing
status: done
owner: Files pictures agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:21Z
parent: T1625
---

## Goal

T1882 checked listing and detail reads. Exercise the thumbnail path used by the current Files browser when a scrolling window closes with work still pending. Keep a second reader open and verify its pictures continue to arrive.

Use generated files and the current queue. Compare cancellation with normal completion. Distinguish memory still in use by a visible viewer from an abandoned image.

## Done when

- [x] Record live requests, released pictures, queued callbacks and work after closing during decode or retry. Repeat enough visits to identify growth or a steady bound. Include the path used on main without the optional persistent store.
- [x] Give a small repeatable check and evidence of any failure. Keep a comparison fix private if needed. State limits for native memory and actual windows.

## Log

- 2026-12-27T01:09Z started
- 2026-12-27T01:10Z The live table uses one visible-picture queue per window, two shared decoder slots and no persistent thumbnail store. A successful picture may remain with Quick Look. I will count release calls and weak reachability separately, and hold a listing refresh to measure outstanding retry callbacks.
- 2026-12-27T01:11Z With one folder refresh held, 96 scroll changes and one steady second reader accumulated 97 refresh callbacks and 97 retry callbacks. They retained the closed queue, even with no file or decoder slot in use. The callbacks drained when the refresh returned.
  - The two foreground-independent decoder slots remained bounded. Three unpublished images were released once each. After 32 normal visits only the viewer’s published picture was still reachable, and it became collectible after the viewer closed.
- 2026-12-27T01:13Z Four generated runs matched the ownership and cancellation expectations. An in-memory comparison shared one folder completion and removed each canceled wait. After closing one reader, one retry remained instead of 97. Only the surviving reader decoded again.
  - With the promise counters disabled, the original queue was still reachable during the wait and the comparison queue was collectible. Both drained after the wait. The checks used generated files and a recording pixel host, with no measurement of native memory or real windows.
- 2026-12-27T01:13Z checked: Record live requests, released pictures, queued callbacks and work after closing during decode or retry. Repeat enough visits to identify growth or a steady bound. Include the path used on main without the optional persistent store.
- 2026-12-27T01:13Z checked: Give a small repeatable check and evidence of any failure. Keep a comparison fix private if needed. State limits for native memory and actual windows.
- 2026-12-27T01:21Z Replayed four combinations, including two without callback counting. A delayed folder read retained the closed queue through 97 retry callbacks on main. The private comparison kept one for the surviving reader and released the closed queue. Both settled with no outstanding work.
- 2026-12-27T01:21Z done

## Result

Scrolling while one refresh waited held departed readers until it finished. Decoders were bounded at two and closed the original files. The private comparison removed obsolete waits without dropping the visible reader’s retry.
