---
id: T2556
title: Sign-in: the screen's program can stall after fast typing
status: in-progress
owner: t2556-state-drawn
area: kit
created: 2026-12-29
updated: 2026-12-29T09:03Z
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
- 2026-12-29T07:19Z The first reading says that it is not the typing: it came again with nobody at the computer, as the screen was about to go dark.
  - The program goes on drawing the moving wallpaper all the while. Only the new state that it was told never counts as drawn.
  - Next: a log of what the program and the desktop say to each other around a stall, and a reading of the way from a state to its picture.
- 2026-12-29T07:19Z assigned: t2556-reader
- 2026-12-29T07:21Z assigned: t2556-state-drawn
- 2026-12-29T07:21Z Read in the code: a new state counts as drawn only when its picture was handed over. While the wallpaper moves the program is often waiting for the desktop's word to draw again; a state that comes just then is answered "not handed over", and the program never asks a second time.
  - This holds only where the card's driver shows pictures strictly one after another, which hosted machines do not do by themselves. It is tried there next, with that way forced.
  - The repair is in the renderer: such a state waits for the desktop's word, and is given up only when the word is overdue.
- 2026-12-29T07:22Z started
- 2026-12-29T07:25Z Wrote a check (lock-drawn) that types at uneven moments while the background moves, and the repair in our renderer fork (branch t2556-late-callback). The check's first run, without the repair, is under way on a hosted machine.
- 2026-12-29T07:35Z The cause is seen on the test computer itself. The program drew the new state and asked whether its picture had been handed over; the answer was no, because an earlier picture was still under way, and it never asked again. The picture was on its way in the same moment.
  - Tried there: with the program asking again a moment later, every state counted as drawn and it did not stall any more.
  - So the repair is not in the renderer but in the one function that asks, which the app switcher and the list of words use too. They could miss a picture in the same way.
- 2026-12-29T09:01Z Hosted starts of the locked screen in the new check: with the repair 2 of 2 drawn whole on arm64 and 2 of 2 on x86_64; without it 1 of 2 on arm64 (the one-after-the-other way never answered its first state) and 2 of 2 on x86_64.
  - The new check (lock-drawn) is red even with the repair and is not fit to land as it is: its background does not move on a hosted machine, and on x86_64 the renderer never said no.
- 2026-12-29T09:03Z The repair stays in the 70th build. The new check of it (lock-drawn) is out again: its background did not move on the machines that run our checks, so it did not test what it says.
  - The repair: on both processors every state of the locked screen was drawn, 80 of 80; without it, one start of two on arm64 showed nothing.
  - The package's own tests hold the rule from now on: two of them fail without the repair.
  - Still to be seen on the test computer with the 26th image.
