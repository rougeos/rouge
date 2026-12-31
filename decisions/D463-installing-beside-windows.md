---
id: D463
title: Beside Windows, Windows makes the room, our system starts after a short list, and 40 GB is the least
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D428]
specs:
  - specs/21-boot-integrity.md
---

# D463: Installing beside Windows

A person can keep Windows and install Rouge beside it on the same disk. Windows itself makes the room, led by our page. When the computer starts, a list shows both for five seconds, and Rouge starts if nobody presses a key. Rouge needs at least 40 GB of room, and the installer warns under 100 GB.

Which system starts by itself, and how long the list stays, can be changed in Settings. Rouge can also go on a disk of its own beside the one with Windows.

**Status:** decided on 2026-12-28 by the owner, answering task T1619. The design is written, and nothing of it is built yet, except that the installer's command can use partitions that somebody made beforehand.

## Context

The first installer erases one whole disk ([D428](D428-the-first-installer.md)). The owner said then that installing beside another system would soon be needed.

Two things make it delicate. New PCs encrypt Windows, often without their owner knowing, and Windows may ask for a recovery key of 48 digits when something about the start of the computer changes. And a mistake in making room can damage the Windows that is there.

## The owner's answer

The owner took all three recommendations, and added:

> We will have boot options in settings to choose the default and choose the delay. We will also make it possible to install on a dedicated disk. 40GB can be the min, but let's show warnings under 100GB.

## The points, and what was weighed

**Who makes the room: Windows.** Our page shows each step in Windows' own disk tool. Later our app that makes the USB stick can do the steps. The other way was that our installer does it all, which is one step less for a person. It cannot do that on an encrypted disk. In a trial with a made-up disk the usual tool also did not notice that the other system was only asleep, which can damage it.

**What starts by itself: Rouge, after a list of five seconds.** The other way was Windows, until the person changes it. Nothing would change for others in the house, but many people would not find Rouge again.

**The least room: 40 GB, with a warning under 100 GB.** The other number was 64 GB, as for a whole disk. That would refuse a laptop with 60 GB free. With 40 GB about 19 are left for the person's own files.

**In every case,** the page first has the person find their Windows recovery key and pause the encryption, before anything is changed.

## Details that are the coordinator's

- The 64 GB for a whole disk (D428) stays. The warning under 100 GB is shown there too.
- The list also shows a Windows that is on another disk. Today it does not.

## What it costs

- A person does the first part in Windows, before our installer starts.
- A computer with both systems accepts at its start what Microsoft signed for Windows, beside what we signed.
- With 40 GB there is little room, and it cannot easily grow later. The screen says so before anything starts.
- None of it has been tried with a real Windows. Before people get it, it needs a session with a person beside a PC that has a fresh Windows and nothing to lose on it.

## Links

- Tasks T1619 (the installer's part), T2351 (the choice in Settings), T745 (the app that makes the stick)
- [specs/21-boot-integrity.md](../specs/21-boot-integrity.md), section 7.1
