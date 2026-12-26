---
id: T1570
title: Sound: the services start with the session, so that they get their priority
status: done
owner: t274-smooth
area: os
created: 2026-12-26
updated: 2026-12-26T04:20Z
parent: T274
---

## Goal

PipeWire and its helpers ask for real-time priority once, at their start. The service that gives it refuses a person who has no session at a screen, and they never ask again.

So sound has no priority over a busy program for an account whose services start before its session. Seen on the test PC on 2026-12-26, whose test account is kept running without a session. An ordinary account starts its services with the sign-in and is not affected.

The sound services start with the session, so that the order no longer matters.

## Done when

- [x] After a start of the computer and a sign-in, the threads that move sound are real time: PipeWire, PipeWire's PulseAudio side and WirePlumber, seen on the test PC
- [x] A test in the image checks it after a sign-in, and is seen to fail without the repair
- [x] An app that plays sound still starts the services when they are not running

## Log

- 2026-12-26T00:06Z assigned: t274-smooth
- 2026-12-26T00:06Z Cause found on the test PC: the service that hands out the priority gives it only to a person with an active session, and the sound services start before there is one. Restarted inside the session, all four threads had it at once.
- 2026-12-26T00:17Z started
- 2026-12-26T00:17Z Cause confirmed in a VM and narrowed: a background session is not refused (polkit allows inactive).
  - It is refused when the services start while the person has no session at a seat: a lingering manager (the TEST image's dev account), or a restart just after a sign-out.
  - A fresh sign-in on an account that does not linger got real time 5 times of 5.
  - Repair committed on base/sound: the two servers start with graphical-session.target; sockets unchanged.
  - Seen in the VM by hand: ordinary without it, all four threads SCHED_RR 20 with it. The image test (in G3) is written, its commands tried in the VM; the image itself is not built yet.
- 2026-12-26T00:21Z reworded the goal; it was:
  - PipeWire and its helpers start with the account, before the desktop's session is there. They ask for real-time priority at their start, are refused because nobody is at a screen yet, and never ask again.
  - So sound has no priority over a busy program. Seen on the test PC on 2026-12-26: none of the four threads that move sound had it after a start of the computer. All four had it after the services were started again inside the session.
- 2026-12-26T00:21Z Correction: an ordinary account is not affected (five fresh sign-ins of five were right in a virtual machine). It is the account whose services run before any session, as the test image's does.
  - The repair is read by the coordinator: base/sound, f62bccfa8. The servers start with the session; an app that wants sound earlier still starts them.
  - A test in G3 checks the threads after a sign-in, and after a sound tool started stopped services. It was seen red without the repair.
  - It goes into the next joint run.
- 2026-12-26T01:01Z In the full run of base/next-1226, together with the desktop's twentieth build (T1572), T1570, T322 and T274's script.
- 2026-12-26T02:41Z blocked: Built and merged into base/next-1226; it waits for that branch's full run (51883545018).
- 2026-12-26T03:00Z checked: A test in the image checks it after a sign-in, and is seen to fail without the repair
- 2026-12-26T03:00Z checked: An app that plays sound still starts the services when they are not running
- 2026-12-26T03:00Z In base/next-1226's full run (51883545018, green on every job: 261 checks pass, 6 only record, none fails). It lands on main now.
- 2026-12-26T04:20Z Seen on the test PC with main's image (1.20261226.5413): after a start and a sign-in, the threads that move sound are real time in all three services.
- 2026-12-26T04:20Z checked: After a start of the computer and a sign-in, the threads that move sound are real time: PipeWire, PipeWire's PulseAudio side and WirePlumber, seen on the test PC
- 2026-12-26T04:20Z done

## Result

On main since 2026-12-26 and seen on the test PC. The sound services start with the session, so their threads get the priority they ask for. A test reads it after every sign-in.
