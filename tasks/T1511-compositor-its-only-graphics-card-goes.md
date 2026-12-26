---
id: T1511
title: Compositor: its only graphics card goes away and it stays, with an empty screen
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T05:52Z
parent: T1306
---

## Goal

When the only graphics card a compositor draws on goes away, it does not go on running with nothing on the screen.

Seen in a VM on 2026-12-24 while the sign-in screen's start was designed (T1306): the compositor drew on the firmware's simple framebuffer, that card was taken away, and another one came. The compositor stayed active on the card that was gone, so its unit never started it again and the new screen stayed empty. A restart ordered by hand was clean, with the cover on the new card after 0.7 s.

It happens on a computer whose graphics driver arrives late. The base starts the sign-in screen on the simple framebuffer after 10 seconds without a card.

## Done when

- [x] The compositor ends with an error when its only card is gone (its unit then starts it again), or goes over to the new card by itself
- [x] A check takes the card away under a compositor and sees a picture on the next one

## Log

- 2026-12-24T22:27Z assigned: t1511-card-gone
- 2026-12-24T22:27Z Taken as the OS coordinator leans: it ends with an error when its only card is gone, and its unit starts it again. Going over to another card while it runs belongs to T985. Since step 3 of T426 a session's windows can come back after such a start.
- 2026-12-24T22:27Z started
- 2026-12-24T22:31Z Code pushed on kit/t1511-card-gone (9312cc7ce): udev watch on the card's device number, exit 1. Next: unit tests, clippy and the trial on vkms in a hosted job (trial branch, its workflow step never lands).
- 2026-12-24T23:01Z Result, branch kit/t1511-card-gone at 99df24f2b, ready for the coordinator.
  - Hosted run 51682285285, vkms: old compositor 3 of 3 rounds fail (never ends); new 0 of 3 (ends in 0.02 to 0.10 s, exit 1; started again, picture on the card): in front, behind another session, started behind.
  - Run 51678895246: a card taken away between opening and the watch ends it; with the look removed it stays.
  - Run 51680149957: 358 unit tests passed, clippy clean, headless run and session_ready PASS; the fault in what decides turns the new test red.
  - Open: if the next card comes more than about 2 s after the first goes, the unit's start limit (3 a minute) is likely used up, since a start with no card exits 1 at once.
- 2026-12-24T23:01Z checked: The compositor ends with an error when its only card is gone (its unit then starts it again), or goes over to the new card by itself
- 2026-12-24T23:01Z checked: A check takes the card away under a compositor and sees a picture on the next one
- 2026-12-24T23:02Z Reported to kit-coordinator.
- 2026-12-24T23:03Z Read by the coordinator: the change is right, and the trial on a virtual card shows it (the old one never ended, the new one ends within a tenth of a second, in front, behind another session and started behind).
  - Added to it: a start that finds no card at all waits up to 10 s for one, so that a driver that takes its time does not leave the unit failed after three quick starts.
- 2026-12-24T23:20Z Both points of the coordinator's review done, branch kit/t1511-card-gone at 2d9af2072.
  - A start with no card waits 10 s at most on udev's word; SIGTERM ends it with exit 0. The new test stands above the next test's comment.
  - Hosted run 51684261121: 0 of 6 rounds failed; with no wait, the 3 no-card rounds fail; with no signals in the wait, the order-to-end round fails (5.10 s). 358 unit tests, clippy, headless run and session_ready PASS.
- 2026-12-24T23:20Z assigned: kit-coordinator
- 2026-12-24T23:20Z Accepted by the coordinator at 2d9af2072 and in the fifteenth joint tree.
  - When the card it draws on is taken away, the compositor ends within about a tenth of a second with an error that names it, and its unit starts it again.
  - A start that finds no card at all waits up to 10 s for one. Ordered to end meanwhile, it ends at once.
  - Tried on a virtual card (hosted run 51684261121): 0 of 6 rounds failed. Without the wait 3 failed, and with a wait that hears no signals 1.
  - Not shown: a real card, the firmware's own framebuffer, the real unit, and a new card whose screen is not known yet, which still fails at once.
- 2026-12-25T05:52Z done

## Result

On main in d8507cef9 and fc8df08db: the compositor ends with an error when its only graphics card goes away, so that its unit starts it again, and a start that finds no card waits up to ten seconds for one; kit run 51730465945 and desktop run 51732877608, read job by job.
Shown with virtual cards in a hosted job, the picture on the next card included. Not shown: a real card, the firmware's own screen, and a card that has no connector yet. The OS side looks at a start with the firmware's screen alone.
