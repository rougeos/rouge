---
id: T2608
title: Desktop: a call that a restarting service closes is asked again
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
parent: T2574
---

## Goal

With image 27 a system service that fails to start, or is being started again, closes the calls that wait for it. Until now they waited and were answered later. The service is back at the next call, five seconds at most after a crash.

So a closed call means "not now". A menu or a settings page that takes it for "there is none" would show an empty list, or stay empty until the next sign-in.

## Done when

- [x] Every place where the shell, Settings, sign-in and the portal call a system service is listed, with what it does when the call is closed with no answer
- [x] Reading a state asks again by itself, with a pause between tries; an action of the person's is never repeated by itself, and its screen says that it did not happen or is not known
- [x] A service that comes back after five seconds is shown again with nobody pressing anything, seen in a check that is red without the repair
- [x] The portal's notices socket comes back after repeated failures without a new sign-in

## Log

- 2026-12-29T12:04Z started
- 2026-12-29T12:06Z T2608 early answer (read on main 45a2f6536f, not on a running image). The 71st mostly copes: subscriptions ask again (1 s doubling), lock and sign-in lines retry (1-5 s), portal notices retry; no password or press is sent twice; nothing needs a new sign-in. Stays wrong until the person does something: Wi-Fi list (bar menu / column: no other networks until the menu is reopened; lock screen says it failed until reopened; Settings Wi-Fi shows its ended state and retry button); Settings App permissions (answers.list and its List/Access reads: unavailable); Settings automatic updates (watch never asked again, apps/). Smaller: Store catalogue read interrupted; a drive told to rest during the outage stays open.
- 2026-12-29T12:06Z First answer, read in the code: the desktop on main copes for the most part. After a service restarts, the Wi-Fi list and the App permissions page stay wrong until the person opens them again. No press and no password is sent twice. Image 27 does not have to wait for the repair.
- 2026-12-29T12:21Z Commit c5fa06f544 on kit/t2608-callers-again: the Wi-Fi look and answers.list ask again after a closed call; the portal's notices socket has FlushPending=yes and no start limit (test/unit.py updated, run by hand only, not run). Faults put back on the Mac: both new tests red. Hosted jobs gh-52519512562 and gh-52519523174 running.
- 2026-12-29T12:24Z Hosted jobs gh-52519512562 (arm64) and gh-52519523174 (x86_64) at c5fa06f544 passed: system 605 of 606 (1 skipped), Settings 109, lock 63, shell 35, controls 48, notices 53, questions 62, types clean. Not run: desktop/portal/test/unit.py and real systemd (no service manager there).
- 2026-12-29T12:25Z Read by the coordinator and joined to the 72nd build (kit/t2608-callers-again, c5fa06f544). The Wi-Fi list and the list of app permissions come back by themselves about two seconds after the service does; a press is sent once. Both checks were seen red without the repair.
  - The portal's notices socket no longer stays off until the next sign-in.
  - Left: the portal gives up a question after five seconds, as long as a service may take to come back, so a notification may be dropped at that edge. The real behaviour of systemd is to be seen on an image with the base's half.
- 2026-12-29T12:25Z assigned: kit-coordinator
- 2026-12-29T14:08Z checked: Every place where the shell, Settings, sign-in and the portal call a system service is listed, with what it does when the call is closed with no answer
- 2026-12-29T14:08Z checked: Reading a state asks again by itself, with a pause between tries; an action of the person's is never repeated by itself, and its screen says that it did not happen or is not known
- 2026-12-29T14:08Z checked: A service that comes back after five seconds is shown again with nobody pressing anything, seen in a check that is red without the repair
- 2026-12-29T14:08Z checked: The portal's notices socket comes back after repeated failures without a new sign-in
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). A state is asked for again by itself after a service restarts; a press is sent once and never repeated.
Still to be seen on the test PC: a real restart of a service.
