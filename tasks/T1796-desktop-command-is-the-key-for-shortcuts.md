---
id: T1796
title: Desktop: Command is the key for shortcuts, in every app
status: in-progress
owner: t1796-command-key
area: kit
created: 2026-12-26
updated: 2026-12-26T21:29Z
---

## Goal

Our design says that on our desktop the key for shortcuts is Command, as on a Mac (D63 and the page of the command system). It is not built: an app of ours on the running desktop takes Control for them and writes "Ctrl+C", as on any other Linux.

Found on 2026-12-26 while the keyboard's layout was read (T1774). On a Mac nothing is missing.

Three things are to be settled first, on a page with a proposal:

- which key it is on a PC's keyboard, where the Windows key lies in another place than Command;
- what apps of other makers get, which know only Control;
- what the screen writes for it on each keyboard.

## Done when

- [ ] A page says which key is Command on a Mac's keyboard and on a PC's, what an app of another maker gets for it, and what stays Control's; the owner has chosen
- [ ] In our own apps on our desktop Command-C copies, and menus, buttons and the list of shortcuts name the key as it is
- [ ] The same holds in every app of another maker as far as the owner's choice goes, and a terminal keeps Control-C for itself

## Log

- 2026-12-26T21:22Z assigned: t1796-command-key
- 2026-12-26T21:22Z started
- 2026-12-26T21:22Z Branch kit/t1796-command-key from origin/main. Reading the command system, the renderer at its pin and the compositor's input before writing the page.
- 2026-12-26T21:26Z Read the command system, the renderer at its pin and the compositor. The renderer already has a per-runtime set of keys for a Mac (KeyPlatform). Two hosted trials started from kit/t1796-command-key-trial (never lands): a text field under the Mac's set, and two GTK windows with Command given as Control to one.
- 2026-12-26T21:29Z Trial 1, text field (hosted run 52011017222, 36 cases, run to its end): told the Mac's set of keys on Linux, the renderer's field copies, cuts, selects all and undoes with the logo key and takes Control-A, E, K as a Mac does, with no patch. Command with a Cyrillic letter does not copy. A first try at other makers' windows did not build (no libudev in the job's container); it now runs on a kit run's compositor (52011404282).
