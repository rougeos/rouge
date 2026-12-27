---
id: T2218
title: Lock: the program that draws the approved lock screen
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:00Z
parent: T1276
---

## Goal

Today a locked desktop shows the compositor's own cover: a plain color, a padlock and a field with dots. The lock screen that the owner approved exists only as a prototype.

This is step 5 of the design page (`desktop/compositor/docs/proposals/lock-and-sign-in.md`, sections 4 and 12): a program of its own, `kit/apps/lock`, started by the compositor, that draws the approved look with the real time and person, the field at the bottom (T1618).

It never sees the password. When it dies or hangs, the cover takes its place and unlocking goes on.

The shared pieces of the lock screen's look come from the setup's draft (T1945).

## Done when

- [ ] The lock program draws the approved look over the locked desktop: time, person, field with its dots, Caps Lock, the wait that is left, on every display
- [ ] Killed, stopped or missing in the middle of a password: the cover stands, the dots go on, the password still opens
- [ ] No letter of the password ever reaches it, and it has no word for "unlock"; a letter typed while one of its menus is open is in the field
- [ ] What it may say to the compositor is read by both outside readers before it lands
- [ ] Pictures against the approved ones, and seen on an image
