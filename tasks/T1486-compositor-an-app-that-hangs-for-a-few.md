---
id: T1486
title: Compositor: an app that hangs for a few seconds under a moving pointer is cut off, and what was not saved in it is lost
status: in-progress
owner: t1486-hung-client
area: kit
created: 2026-12-24
updated: 2026-12-24T18:28Z
parent: T120
---

## Goal

An app is busy for a few seconds: it opens a large file, or waits for a slow disk. Meanwhile the person moves the pointer over its window. The desktop sends it each movement. It reads none of them, and when its small store of 4 KiB beside the socket's own is full, the desktop ends its connection. The app is gone, with what was not saved in it.

Seen by the OS side in the trial of the memory guard (T1308): a window that was stopped survived 400 movements and was gone after 1,500. A mouse that reports 1,000 times a second does that in a second and a half.

The library has a call for a larger store for each client. That alone moves the limit from seconds to half a minute. So a client that does not read is also sent no further movements, and the present place once it reads again.

The bound on floods stays: what is kept for one that never reads has an end.

## Done when

- [ ] Measured first, with a real app and with the test client: how long an app may stand still under a pointer that moves 125, 500 and 1,000 times a second, before it is cut off. The same for scrolling, a key that repeats, and a window that is being resized
- [ ] An app that stands still for 60 s under a pointer moving 1,000 times a second is still there after it, and gets the pointer's present place, not a minute of old movements
- [ ] What the desktop keeps for an app that reads nothing is bounded, for one client and for one app with all its clients, and the README says how much. One that asks without end and reads nothing is still cut off
- [ ] An app that answers sees no difference: no movement is held back or put together for it
- [ ] Checks on both processor types, each seen to fail with its fault put in

## Log

- 2026-12-24T18:25Z assigned: t1486-hung-client
- 2026-12-24T18:25Z started
- 2026-12-24T18:28Z Read the library: 4 KiB store per client; flush(Some(client)) answers WouldBlock while the socket is full, so a stalled client can be known without a patch. Measuring in hosted job gh-51643866852.
