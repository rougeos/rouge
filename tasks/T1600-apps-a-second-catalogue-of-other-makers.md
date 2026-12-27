---
id: T1600
title: Apps: a second catalogue of other makers' apps, with its keys in the image
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T20:18Z
---

## Goal

The image can carry the keys of a second catalogue of other makers' apps, beside Flathub, so that a person can install from it with nothing to add by hand.

Relayed by the agent that builds the catalogue, as the owner's wish; the owner has not said so on the board yet.

Its keys stay apart from ours. The folder that our own source trusts (`/usr/share/ostree/trusted.gpg.d`) never holds them, so that a key of the catalogue can never sign one of Rouge's own apps.

It waits for the catalogue to be online at an address that lasts.

## Done when

- [ ] The owner has said that this source is in the image, whether it is on for everyone from the start, and who holds its keys
- [ ] Its keys have a file of their own in the image, named for that source alone; a test shows that they cannot sign an app of ours, and that ours are not needed for theirs
- [ ] It cannot offer an app under our own ids, and it is settled what a person gets when Flathub has the same app
- [ ] A key of it can be changed and withdrawn with an OS update, and the check for keys near their end covers it

## Log

- 2026-12-26T14:26Z Sixteen third-party apps were tried on the test PC under the system's permissions, with nothing added.
  - Fourteen start. One needs X11 (T919). One is packed wrongly by its maker.
  - What some of them ask for and do not get, without failing: a place for passwords (now on main, T1536), an icon in the menu bar, notifications through the portal, and the drawing tablet's protocol.
- 2026-12-26T20:18Z To build with it: when the address behind a source's name changes, the person is asked, and updates from that source wait until they answered. Today an installed app follows the name wherever it leads (from Apps' question T1773).
