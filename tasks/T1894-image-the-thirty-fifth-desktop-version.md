---
id: T1894
title: Image: the thirty-fifth desktop version
status: in-progress
owner: t1-pin-35
area: os
created: 2026-12-27
updated: 2026-12-27T01:43Z
---

## Goal

The image gets the thirty-fifth desktop version (bdbc2b254), which holds the thirty-fourth.

What a person notices: apps that were open start again after a sign-in, and Command is the key for shortcuts in our own apps.

Our image tests follow: those that press a shortcut, and those that count which apps run after a sign-in.

## Done when

- [ ] The image holds the desktop at bdbc2b254, with its license texts and its interfaces checked
- [ ] Image tests that press a shortcut in our own apps press the right key, and one test shows Command at work
- [ ] One image test signs out with an app open and finds it open again after the sign-in
- [ ] The Store's own way of telling whose catalogue it reads runs in F14 with the results Apps expects (T1869)
- [ ] A full run is green

## Log

- 2026-12-27T01:32Z started
- 2026-12-27T01:32Z 12 pins moved to bdbc2b254 in os/elements; fetching vendored sources (node-host, compositor, kit system)
- 2026-12-27T01:38Z Looked for shortcuts pressed in our apps: integrity.py (launcher's logo+space is the compositor's; 'a' in X11 apps; typed text), guest scripts, lab/smooth-guest.py (logo+space, Esc), lab/kvm.sh and ssh.sh (releases only). None presses Control in our apps.
- 2026-12-27T01:38Z Added in G7: logo+W closes Files' window; the tests' Flatpak app open at the sign-out is back after the next sign-in, behind Files (T1806). Store's catalogue reading added to F14 (73 to 78 checks); launcher.bst checks 'restores = yes'
- 2026-12-27T01:40Z All local checks passed (lint-job tools, harness tests, source fetch for node-host, compositor, system, portal). Committed locally; waiting for the coordinator to read the diff before the push.
- 2026-12-27T01:43Z Coordinator read the diff; pushed base/desktop-35 (971fc55b7) with [image] [integrity:play] [accounts]
- 2026-12-27T01:43Z Restored test app: the desktop runs its desktop entry's Exec, which carries the mode and --seconds 60 (the client needs a mode), so it starts as the test expects. Run 52039673601 in progress.
