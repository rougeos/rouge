---
id: T2556
title: Sign-in: the screen's program can stall after fast typing
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T07:15Z
---

## Goal

On a real computer with a card, at the sign-in screen, the program that draws the screen stopped answering, more than once. The desktop showed its cover, ended the program and started it again.

The person can still sign in: what was typed was checked, and a new program drew the screen again. But the field and the names are gone for a moment while a password is typed.

What is known (os-coordinator, 2026-12-29, the 67th build):

- Both times it came shortly after letters typed much faster than a person types, by the lab's keyboard.
- The first time the moving wallpaper had been drawn for a while.
- The card's driver reported no fault.

What is not known: whether the typing or the moving wallpaper is the cause, and in what the program waits.

## Done when

- [ ] What the program waits in is named, from a reading at the moment it stalls
- [ ] Repaired, with a check that fails without the repair: fast typing after a while at the sign-in screen
- [ ] Seen on the test computer: typing fast at the sign-in screen ten times, and the program answers each time

## Log

- 2026-12-29T07:15Z A watcher is ready for the test computer: it reads what each thread of the program waits in around the moment the desktop says that it does not answer.
  - It is to be run in three cases: fast typing after a while, fast typing at once, and typing at a person's pace after a while.
- 2026-12-29T07:15Z started
