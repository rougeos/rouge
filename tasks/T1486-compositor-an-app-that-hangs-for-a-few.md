---
id: T1486
title: Compositor: an app that hangs for a few seconds under a moving pointer is cut off, and what was not saved in it is lost
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T23:09Z
parent: T120
---

## Goal

An app is busy for a few seconds: it opens a large file, or waits for a slow disk. Meanwhile the person moves the pointer over its window. The desktop sends it each movement. It reads none of them, and when its small store of 4 KiB beside the socket's own is full, the desktop ends its connection. The app is gone, with what was not saved in it.

Seen by the OS side in the trial of the memory guard (T1308): a window that was stopped survived 400 movements and was gone after 1,500. A mouse that reports 1,000 times a second does that in a second and a half.

The library has a call for a larger store for each client. That alone moves the limit from seconds to half a minute. So a client that does not read is also sent no further movements, and the present place once it reads again.

The bound on floods stays: what is kept for one that never reads has an end.

## Done when

- [x] Measured first, with a real app and with the test client: how long an app may stand still under a pointer that moves 125, 500 and 1,000 times a second, before it is cut off. The same for scrolling, a key that repeats, and a window that is being resized
- [x] An app that stands still for 60 s under a pointer moving 1,000 times a second is still there after it, and gets the pointer's present place, not a minute of old movements
- [x] What the desktop keeps for an app that reads nothing is bounded, for one client and for one app with all its clients, and the README says how much. One that asks without end and reads nothing is still cut off
- [x] An app that answers sees no difference: no movement is held back or put together for it
- [x] Checks on both processor types, each seen to fail with its fault put in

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
- 2026-12-24T20:39Z Head fd7905349 (main merged). Step behind passes on both renderers; each of its faults was seen red (gh-51660665268). The whole desktop run with x86_64 is started (51663274153).
- 2026-12-24T20:49Z Kit coordinator: every one of the eleven faults put back is caught (gh-51660665268), and the outside reading is done. Two things come back.
  - A click or a key made while the app hung stayed with the compositor after the app went on, until something else happened. The check hid it, as it turned the compositor's loop before each look. The compositor will watch such an app's socket until it has room again.
  - An app that asks for many things in one go right after a pause could be ended for it. It is counted instead, and only the one that holds the most is ended when room runs out.
- 2026-12-24T20:49Z Reviewed by the coordinator: repairs under way (a watch for room while a client is full; how many descriptors a full client holds is counted, not ended on; two small ones).
- 2026-12-24T20:51Z Repairs on kit/t1486-hung-client at 61efd049d: the step and all faults run in hosted job gh-51664978217. The earlier desktop run (51663274153) is on the head before them.
- 2026-12-24T21:14Z Kit coordinator: the job on the repaired code (51664978217) is read, and it does not prove the newest repair yet. The check itself is at fault, not the compositor.
  - It stopped halfway in the clean run, it counted the test's own connections, and what it should show (a key arrives with nothing else happening) was helped along by the test's own connections closing. It is made right before the desktop run.
- 2026-12-24T21:16Z Read the job of 61efd049d: the step's clean run had not finished (the check counted its sockets as some closed under it, and compared with a number taken while its own connections were open). The check is repaired (f70092eed), the code of the change is as it was. Clean and every fault run again on a hosted runner (gh-51668369975), each run counted only with its final line.
- 2026-12-24T22:11Z The step passes clean on both renderers (31 lines, gh-51674969000), and its faults are red as named (gh-51671584449, gh-51674969000): the check's clients answer no ping now, so nothing they send wakes the loop. Head c1cdebf6f; desktop run 51676081660 with x86_64.
- 2026-12-24T22:30Z Desktop run 51676081660 (x86_64 included) passed whole on c1cdebf6f: all parts on arm64 and x86_64, touchpad and portal. Ready for the coordinator to read and land.
- 2026-12-24T22:30Z assigned: kit-coordinator
- 2026-12-24T22:30Z Kit coordinator: accepted at c1cdebf6f. Its own desktop run 51676081660 is read, 6,030 checks on each processor type and no failure, and so is the fourteenth build's (51676250249, 6,070 each).
  - Each of the 16 faults put back was seen red.
  - Not shown: gestures and holds that begin or end while an app stands still, a change of its scale meanwhile, relative motion with a locked pointer, GTK 4 and Qt apps on the repaired build, and a real machine.
- 2026-12-24T23:09Z checked: Measured first, with a real app and with the test client: how long an app may stand still under a pointer that moves 125, 500 and 1,000 times a second, before it is cut off. The same for scrolling, a key that repeats, and a window that is being resized
- 2026-12-24T23:09Z checked: An app that stands still for 60 s under a pointer moving 1,000 times a second is still there after it, and gets the pointer's present place, not a minute of old movements
- 2026-12-24T23:09Z checked: What the desktop keeps for an app that reads nothing is bounded, for one client and for one app with all its clients, and the README says how much. One that asks without end and reads nothing is still cut off
- 2026-12-24T23:09Z checked: An app that answers sees no difference: no movement is held back or put together for it
- 2026-12-24T23:09Z checked: Checks on both processor types, each seen to fail with its fault put in
- 2026-12-24T23:09Z done

## Result

On main in 966eba18f: an app that stands still under a moving pointer keeps its connection. It is sent no movement that it cannot take, and gets the pointer's present place when it reads again; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
What is kept for it is bounded, and an app that asks without end and never reads is still ended. Each of the 16 faults put back was seen red.
Not tried with a real app of another maker on a real machine.
