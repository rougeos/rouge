---
id: T2722
title: Dev environments: the installed Terminal reaches its sessions
status: in-progress
owner: t2722-terminal
area: os
created: 2026-12-30
updated: 2026-12-31T05:13Z
parent: T2354
---

## Goal

Our Terminal is a sandboxed app like the others. The service that keeps terminal sessions answers only programs outside a sandbox today, so an installed Terminal could not reach it.

It gets that one socket, by the same proof of the caller that Software has. It is on the way to working on an M1 laptop with this system.

## Done when

- [ ] Terminal, installed as a sandboxed app signed by our source, lists environments, opens a session, attaches, resizes and detaches
- [ ] Any other sandboxed app, and one that only has Terminal's name, does not get the socket
- [ ] Apps have the interface and a stand-in to try against

## Log

- 2026-12-30T04:21Z started
- 2026-12-30T04:23Z Began. Reading how Software is let in; the Terminal gets the sessions socket the same way.
- 2026-12-30T04:55Z The service answers the image's Terminal from its sandbox, and the image gives it that one socket. Unit tests pass; a trial on a test image runs.
- 2026-12-30T05:33Z assigned: os-coordinator
- 2026-12-30T05:33Z assigned: t2722-terminal
- 2026-12-30T06:26Z Trial on an x86_64 test image: a stand-in Terminal reaches its sessions, others are refused, and Apps' session client passes inside and outside its sandbox. A full image run with it is still to come.
- 2026-12-30T06:33Z Tried on an x86_64 test image: the installed Terminal's sandbox reaches its sessions, other apps, copies and other accounts are refused, and the apps team's real client passes in it. The change is in image 32; two outside readers have it.
- 2026-12-30T06:42Z Two outside readers have read the change. Their points are being repaired together with those of Software's right to install, as both use the same check of the caller.
- 2026-12-30T08:58Z Done and read; it waits in the next image together with Software's right to install (T516), whose shared proof it uses.
- 2026-12-30T10:38Z Ready and in image 32 since this morning; its agent has finished. It waits for one answer: the check of who is asking, which it shares with Software's installs, may refuse apps of the image on a real image (T516). Image 32 is held until that is known.
- 2026-12-30T14:54Z In image 32, whose full run goes since 14:56Z (52774644614).
- 2026-12-31T05:13Z Coordinator: the package of the real Terminal is a task of its own now, T2866. The last points here are shown with it.
