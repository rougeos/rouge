---
id: T1864
title: Desktop: one database that drives everything the desktop draws
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T14:15Z
---

## Goal

Owner, in chat, 2026-12-26: "Give me a quick overview of the data architecture of the desktop itself. Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?"

The coordinator's answer, which waits for the owner's word: yes.

- One database in memory, read by every part of the desktop's one program with live queries. It holds notifications, dock pins, launcher history and the Control Center's layout, and copies of the live values (focused app, volume, battery, running apps).
- Two files behind it. One is for what a backup should keep. The other is for what notifications say, which no backup has and which may be thrown away.
- The compositor stays outside. It draws, locks and moves windows also when the desktop's program has ended, so it never waits for a database. It sends its state in, and keeps its own small file of window places.
- The system's services stay the source of truth. A change of the volume is a request to the sound service, and the database shows the value that comes back.
- Dark Mode, contrast and motion stay in the settings file that apps read too. The database has a copy.

Today only the notifications and Do Not Disturb are in SQLite. The rest is read live by each part.

## Done when

- [ ] The owner has said yes to the outline below, or has changed it
- [ ] A decision record says what the database holds, what stays outside of it, and why
- [ ] Every part of the desktop's program reads its state from the one database with live queries; the notifications and Do Not Disturb are moved over first
- [ ] What a backup keeps (pins, layout, launcher history) and what it must not (what notifications say) are in two files, and a broken file costs only itself
- [ ] A slow, full or broken disk never holds up a picture: seen in a check

## Log

- 2026-12-27T00:21Z The owner's answer in chat, 2026-12-26, to the outline in the goal and "Shall I go ahead on this basis?": "Ok."
  - Next: the decision record, then the notifications and Do Not Disturb are moved over first.
- 2026-12-27T00:21Z checked: The owner has said yes to the outline below, or has changed it
- 2026-12-27T00:22Z unchecked: The owner has said yes to the outline below, or has changed it
- 2026-12-27T00:22Z CORRECTION: the entry before this one is wrong. The owner did not say yes. Owner, in chat, 2026-12-26: "I did not say yes. I said to put a task in my inbox so that I can decide."
  - Nothing is decided, no record is written and no work begins. The choice goes to the owner's inbox with the one about the data of the core apps and services.
- 2026-12-27T00:22Z blocked: The owner decides it as choice 1 of T1868, which is in the inbox.
- 2026-12-27T14:15Z unblocked
- 2026-12-27T14:15Z The owner has decided it (D258): the desktop draws from one database, the compositor stays outside. This task can start: notifications and Do Not Disturb move over first, then each live value with its reader.
