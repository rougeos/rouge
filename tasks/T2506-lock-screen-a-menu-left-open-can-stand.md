---
id: T2506
title: Lock screen: a menu left open can stand in the first picture after a rest
status: in-progress
owner: t2424-accounts-reset
area: kit
created: 2026-12-29
updated: 2026-12-29T02:26Z
parent: T2219
---

## Goal

A menu of the locked screen's bar that is open when nobody sees the screen any more can be in the first picture seen afterwards. A person would see it at a wake.

Seen on a hosted runner in trials of the step alone under load (gh-52418441826, gh-52420517554): the whole Power menu, or a faded one, stood in the first frame after the return in 5 of 40 rounds. It was gone at once afterwards.

The check lock.no-menu-as-it-is-seen-again catches only some of these. It counts near-white pixels and lets up to 20 pass, and the menu's gray counted as 10 with all of it on screen.

Not found yet: why. A likely line of search is that the menu leaves with its exit animation, which gets no frame while the screen is not seen, so that it stays at or near its first frame.

## Done when

- [ ] The first picture after a rest never has a menu, over at least 40 rounds under load
- [ ] The check fails on such a picture, seen with the fault put back

## Log

- 2026-12-29T01:19Z assigned: t2424-accounts-reset
- 2026-12-29T01:21Z started
- 2026-12-29T01:21Z Cause, read in the code: as the screen rests the compositor first says {"menu":"closed"} and only then that the screen rests. The lock program closes its menu on the first by itself, so with the standard exit, which gets no frame while nobody sees the screen. The bar going away at rest does not take a menu that is already leaving.
- 2026-12-29T01:23Z Repair on kit/T2506-lock-menu (678b2d6ef5): as the screen rests the compositor forgets the menu without the word; the program takes it off with its bar at once. The check now holds the whole first picture against one with nothing opened, and asks the same of the question before a restart. Trial of 40 rounds with and without the repair running (gh-52424698097).
- 2026-12-29T02:02Z If the job is cut off at its limit, the rounds are split into two jobs of 20 each (agreed with the coordinator).
- 2026-12-29T02:25Z gh-52424698097, gh-52430365884, gh-52430386355: comparing the whole first picture pixel by pixel, the whole menu is in it in about half of the rounds, with or without the two repairs tried (no menu-closed word at rest; a state at rest landing without motion). So the cause written above is not the main one. Branch kit/T2506-lock-menu is not to be joined. Not yet known: why the picture handed over at rest still has the menu.
- 2026-12-29T02:26Z The first repair is withdrawn: over the whole screen the menu is in the first picture as often with it as without. The cause is not known yet; one job is to say what the program drew and when. For the desktop's 69th build or later.
