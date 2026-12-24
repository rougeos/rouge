---
id: T1486
title: Compositor: an app that hangs for a few seconds under a moving pointer is cut off, and what was not saved in it is lost
status: in-progress
owner: t1486-hung-client
area: kit
created: 2026-12-24
updated: 2026-12-24T19:25Z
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
- 2026-12-24T18:59Z Kit coordinator: the first three measurements say nothing. The script started the desktop without the switch for test input, so every movement was refused, and the replies were not read. Told to the agent, with a guard for each case; the shared brief has the rule now.
- 2026-12-24T19:18Z Measured (gh-51650632986, arm64, headless; probe, GTK 4.22, Qt 6.11 stopped by SIGSTOP). Events until cut off, probe / GTK / Qt:
  - movement 425 / 423 / 425 (at 125, 500, 1000 a second: 3.4, 0.85, 0.43 s)
  - finger scroll 381 / 352 / 352 (2.8, 0.70, 0.35 s)
  - wheel 352 / 335 / 335
  - key press and release 363 / 363 / 363. A held key's repeats are made by the app: nothing is sent.
  - window resize: never (6,000 moves; configures stop at 64 unacknowledged).
  - The kernel's buffer fills first and counts sends, not bytes (278 sends of 8 to 60 B); then the 4 KiB store (146 movements of 28 B).
- 2026-12-24T19:25Z Built as accepted (commits 9b9dec84b, 1f796fda9 on kit/t1486-hung-client, from kit/joint-m1): behind.rs, step behind. Checks and faults in hosted job gh-51652515145.
