---
id: T2036
title: Files — Should a USB drive be ready to use as soon as you plug it in?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-28T05:29Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2031
priority: high
---

## Goal

Decide whether the computer should make a USB drive’s files available to apps right away or wait until you choose it in Files or an Open or Save dialog.

This is about ordinary drives. A drive with a password still needs unlocking. Scheduled backups work separately.

## Choice

You plug in a USB drive full of photos. Its name appears in the Files sidebar either way. No window pops up.

Should the computer make the photos available right away, or wait until you click the drive? If it gets the drive ready right away, you need to eject it even if you never look at the photos. If it waits, you can unplug an unused drive without ejecting it.

Now imagine you’re looking at the photos and close your laptop. Some laptops briefly cut power to the drive during sleep. When you unlock the laptop, should the photos come back on their own?

I’d wait for the first click, then bring your photos back after sleep. That leaves unused drives alone and lets you pick up where you left off.

1. Wait for my click when I plug it in and again if it lost power during sleep.
2. Get every drive ready automatically when I plug it in and after sleep.
3. Wait for my first click. After sleep, reconnect only what I was using.

Lean: 3

## Done when

- [ ] Record the choice in the Files spec and tell OS and Kit which interactions they need to support.

## Log

- 2026-12-27T11:43Z asked: Imagine plugging in a drive with two volumes, Photos and Archive. Both appear in Files. When should the system mount them?
  - On demand keeps Archive idle if you only open Photos. Mounting both on connection makes them ready before your first click. Neither needs to open a new window.
  - (1: Mount each volume when I open it in Files or a file dialog.; 2: Mount eligible volumes automatically when I connect the disk.)
- 2026-12-27T12:32Z reworded: Your drive has two volumes, Photos and Archive. Both show up in Files immediately. When should their files be ready?
  - If the drive stays connected and powered through sleep, open volumes stay open. If USB power drops, the computer treats it as a new connection, even if you never unplugged it.
  - The third option would reopen Photos if you had it open and a matching volume returns shortly after wake. It would wait for you to unlock your screen. An identical copy could match.
  - No option resumes interrupted writes or renews old document access. If the wake trial falls short, the third option would require a click after power loss.
  - (1: Open each volume on first click, including after USB power loss.;
  - 2: Open all eligible volumes automatically on connection and after wake.;
  - 3: Open on first click. After wake, automatically reopen the volumes I was using.)
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:26Z answered: I have 0 idea what you're talking about or asking. You need to explain WAAYYYY better.
- 2026-12-28T05:29Z started: The owner asked for a clearer explanation. I’ll separate what happens when you plug in a drive from what happens after sleep.
- 2026-12-28T05:29Z reworded the title; it was: Files — When should a connected disk become available?
- 2026-12-28T05:29Z reworded the goal; it was:
  - Keep the disk visible when it is connected. Decide when Files should ask the system to mount an ordinary unlocked volume. This choice is independent of the checks for a safe eject.
  - A backup drive that someone has already set up has its own schedule. A locked volume still needs authorization.
- 2026-12-28T05:29Z asked: You plug in a USB drive full of photos. Its name appears in the Files sidebar either way. No window pops up. Should the computer make the photos available right away, or wait until you click the drive? If it gets the drive ready right away, you need to eject it even if you never look at the photos. If it waits, you can unplug an unused drive without ejecting it. Now imagine you’re looking at the photos and close your laptop. Some laptops briefly cut power to the drive during sleep. When you unlock the laptop, should the photos come back on their own? I’d wait for the first click, then bring your photos back after sleep. That leaves unused drives alone and lets you pick up where you left off. (1: Wait for my click when I plug it in and again if it lost power during sleep.; 2: Get every drive ready automatically when I plug it in and after sleep.; 3: Wait for my first click. After sleep, reconnect only what I was using.)
