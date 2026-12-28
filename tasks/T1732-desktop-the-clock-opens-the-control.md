---
id: T1732
title: Desktop: the clock opens the Control Center, with the tiles that work today
status: in-progress
owner: t1732-column
area: kit
created: 2026-12-26
updated: 2026-12-28T02:38Z
blocked: Built and on main. Left is one look at it on a published image: the base's fifteenth carries it.
parent: T1599
---

## Goal

The first real version of the column that the owner approved on 2026-12-26 (T203): "Rest of design is good. Let's ship that for not. We'll iterate for details later."

It holds the tiles that a service of the system stands behind today: volume, brightness of the built-in screen, the battery, Dark Mode, and Accessibility with contrast and motion. Notifications come in the next step; until then nothing is said under the tiles.

Nothing on main writes the file that says Dark Mode, contrast and motion. So a new family of the framework's helper comes first.

The page: kit/docs/proposals/notifications-and-controls.md, sections 1, 7 and 9. The look: kit/design/notifications.md, section 15.

## Done when

- [x] Dark Mode, Increase Contrast and Reduce Motion are changed from an app or the desktop through the framework's helper, and the file survives two writers at once and a full disk
- [x] The clock opens and closes the column in the desktop's program, with the approved look, by the pointer and by the keyboard
- [x] Volume, brightness, the battery, Dark Mode and Accessibility work in it, and a tile without its service is not there
- [ ] Seen under our compositor with real windows, and by the owner on the real system

## Log

- 2026-12-26T17:25Z assigned: t1732-column
- 2026-12-26T17:25Z started
- 2026-12-26T17:26Z Read the brief, the page and the code. Branch kit/t1732-column from origin/kit/joint-hh-2. Plan sent to kit-coordinator; waiting for the answer before code.
- 2026-12-26T17:31Z kit-coordinator accepted the plan with changes (broken file put aside as appearance.json.broken). Part 1 written: 76a25184d on kit/t1732-column. Three hosted jobs running: the checks, eight faults, and an end-to-end trial with the real portal.
- 2026-12-26T17:51Z Part 1 (appearance family) is done on kit/t1732-column at 38b58a4d7.
  - 33 appearance checks pass; eight faults each turned their lines red.
  - Package tests: 126, 125 passed, 1 skipped, 0 failed. Clippy of kit-system clean.
  - Trial with the real portal service and front end: 17 passed, 0 failed (a window and a top bar of ours turn while shown).
  - Not run: a kit workflow run, a real GTK app, the built image.
- 2026-12-26T17:54Z Part 1, the setting behind Dark Mode, contrast and motion: read and accepted (kit/t1732-column 38b58a4d7). 33 checks; each of eight faults put back is caught. A real desktop service with it: 17 of 17, and windows of ours turn dark and back.
  - It leads the next build. The battery is plain text in the column until there are power modes to choose: nothing that looks pressable and does nothing.
- 2026-12-26T17:57Z Part 2: the column's package (kit/apps/shell-controls) is written and pushed with the clock wiring, the feed's area and motion lines, the brightness source and the piece file's area key; types, tests and canvas pictures are running in a hosted job. The behaviour part waits for T1731's branch.
- 2026-12-26T18:06Z Part 2: clippy, system, package and prototype tests passed in the hosted job; its type errors (message values where a string was typed, a focus call) are fixed; canvas pictures looked at. Main and kit/t1731-edge merged, a whole kit run started with the column's behaviour part.
- 2026-12-26T18:34Z Part 2: the column's part passes under T1731's compositor (14 checks) and 11 of 14 faults were seen red in a hosted job; the three others showed two test gaps (the battery tile check could not fail) and one badly made fault, now repaired. The menu bar's check also showed that the column followed the power service all the time: the display's light is now followed only while the column is open. Final run started.
- 2026-12-26T19:11Z Part 2: the review's five points are done. The column's part has 19 checks, eight clean repeats in a row on e56040dda, and four faults for the new checks each seen red. Found on the way: no key opens a menu out of a shell surface, so the Accessibility menu needs a pointer (task T1756).
- 2026-12-26T19:12Z Both parts are in the next build's tree, with the edge (T1731); its whole runs are 51995198648 (kit) and 51995202719 (desktop).
  - The column's own part: 19 checks, clean in 8 of 8 runs, and each of the 18 faults put in by hand seen red. Looked at by the coordinator in the canvas: a muted volume showed the speaker with its waves; it is crossed now, as in the overlay of the volume's keys.
  - Not done: a key that opens the Accessibility tile's menu (T1756), and a look on a real machine.
- 2026-12-26T19:43Z From the OS coordinator: the change of `os/elements/kit/launcher.bst` has to come with the pin of the thirty-first, not with its landing. The image is still built from the desktop's version before, whose program has no `area` line, so the new check would stop every image build of `main`. The OS side brings the file in the commit that moves the pin.
- 2026-12-26T20:25Z checked: Dark Mode, Increase Contrast and Reduce Motion are changed from an app or the desktop through the framework's helper, and the file survives two writers at once and a full disk
- 2026-12-26T20:25Z checked: The clock opens and closes the column in the desktop's program, with the approved look, by the pointer and by the keyboard
- 2026-12-26T20:25Z checked: Volume, brightness, the battery, Dark Mode and Accessibility work in it, and a tile without its service is not there
- 2026-12-26T20:25Z On main (186cef199). The whole runs are clean on both processor types: kit 51995198648, desktop 52001093277.
  - Left: the owner sees it on the real system, once an image has this version.
- 2026-12-26T22:05Z Nothing to do here: part 2 is accepted and in the thirty-first build's tree (kit/joint-ii-1); waiting for its whole runs (51995198648 kit, 51995202719 desktop) to be read.
- 2026-12-26T22:09Z On main since the thirty-first build (186cef199); its runs were read green the same evening. The entry before this one is out of date. Left: the last item, on an image.
- 2026-12-28T02:38Z blocked: Built and on main. Left is one look at it on a published image: the base's fifteenth carries it.
