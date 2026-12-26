---
id: T1554
title: Image: the desktop's eighteenth build
status: done
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T16:50Z
---

## Goal

The image takes the desktop's eighteenth build, e1bc2480f.

New in it: a button held down while an app opens a menu is followed until it is let go, wherever the pointer is, and only that app hears it (T1550).

The rule for network cards that are asked to wake the computer (T090) rides along, so that both take one full run.

## Done when

- [x] Every element built from our repository names the new commit, and the sources' digests match
- [x] One full run with the wake rule (T090) is green
- [x] Looked at on the test PC: a menu opened with the button held, and the wake rule on the real card

## Log

- 2026-12-25T14:44Z started
- 2026-12-25T14:46Z Pushed 2566c6d4f on base/joint-3: pin e1bc2480f in 12 elements, one new digest (kit/node-host.bst), offered list equals the table (30), local checks pass. Waiting for the base run.
- 2026-12-25T14:54Z On base/joint-3 with the wake rule (T090). One changed digest, as expected. Full run 51801986090 is going.
- 2026-12-25T15:52Z Base run 51801986090 (2566c6d4f) passed: integrity 86 pass, 4 recorded, 0 fail; SR1's card_rule true (disabled, then enabled with a drop-in); module compiled (14.9 min x86_64, 11.5 min aarch64); no crate digest failure.
- 2026-12-25T15:54Z checked: Every element built from our repository names the new commit, and the sources' digests match
- 2026-12-25T15:54Z checked: One full run with the wake rule (T090) is green
- 2026-12-25T15:54Z On main with the wake rule. Full run 51801986090, read by the OS coordinator: 260 pass, 6 recorded, none failed. Left: the look at the test PC, once main's run has made its image.
- 2026-12-25T16:34Z assigned: os-coordinator
- 2026-12-25T16:50Z checked: Looked at on the test PC: a menu opened with the button held, and the wake rule on the real card
- 2026-12-25T16:50Z done

## Result

On main since 2026-12-25 and seen on the test PC.

- In the browser's page menu: with the button held from the press on, letting go on an entry chooses it. Letting go over another window does nothing in that window, and the menu stays open.
- The network card follows what is asked of it: with nobody asking it may not wake the computer, asked again it may, also when the card appears a second time.
- The desktop starts with its apps in place, also after a power cut. Nothing failed.
