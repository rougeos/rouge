---
id: T1991
title: Image: the desktop's thirty-eighth version, with our emoji font
status: done
owner: t1894-desktop-35
area: os
created: 2026-12-27
updated: 2026-12-27T15:44Z
parent: T1966
---

## Goal

The image carries the desktop's thirty-eighth version (0a4ee3a16 or the desktop's commit under it on main) and, in the same image, the system's own emoji font (T131).

With it: emoji as large as a Mac's in our apps, the short blink of a menu's chosen row, menus that close when the screen changes, long names that fade at their end, and the model of virtual desktops, which has no key yet.

The two belong together: the new size rule without the new font draws emoji too large, the font without the rule too small.

## Done when

- [x] All desktop elements name the new version, and the emoji font's element is in the test and development images
- [x] On the image the emoji font is ours, by its version and checksum, and an app in a sandbox sees it too
- [x] A line with an emoji is looked at in a picture: one of our apps, a GTK program
- [x] A full run is green and read

## Log

- 2026-12-27T07:09Z started
- 2026-12-27T07:09Z assigned: t1894-desktop-35
- 2026-12-27T07:10Z base/desktop-38 from base/joint-10: the font commit picked (one clash in own-elements), main at c5eeac4b6 merged for the renderer's license lines, 12 refs moved. c5eeac4b6 is the newest commit up to 0a4ee3a16 that changes what goes into the image (the two after it are CI and a test); it holds the renderer's pin and the later Files and Software commits.
- 2026-12-27T07:16Z Pushed base/desktop-38 at 5c2f60243 (run 52073866289: image, lint, integrity F1 and G7). Font's notice line added, marked not decided: the owner's yes is in T131's question, with no numbered decision yet. Picture G7-emoji.png comes with this run.
- 2026-12-27T07:19Z The font's notice names D253 (main at f40697fe2 merged for it); committed, to go with the next push. The font element takes no version from the framework, so the pin stays c5eeac4b6.
- 2026-12-27T08:21Z Size: the font is 58.4 MB and does not compress; the flat one it replaces is 10.7 MB (9.9 compressed). The image's download grows by about 48 MB compressed.
- 2026-12-27T08:25Z 39th desktop (ae8d13980) pinned and main taken over, committed and not pushed until the 38th's run is read. Local checks pass; vendored digests unchanged; nothing under kit/system changed; the new account and network calls use services the base already has.
- 2026-12-27T08:30Z Run 52073866289 read: F1 green; G7 red in one check only, the sandbox's emoji (flatpak run refused with a read-only file system where the test started it), test repaired; Files' picture is good, the GTK window lay behind it and gets its own picture now. Pushed with the 39th.
- 2026-12-27T08:33Z Run 52073866289 read: green but for one check of the test itself (how it started a sandboxed program), repaired and running again.
  - The picture shows the emoji whole and at the height of the text, in Files. The download grows by about 48 MB.
  - The 39th desktop is pinned in the same branch: run 52081710318.
- 2026-12-27T09:33Z Run 52081710318 (beb4bc92d) green: play and graphics, the sandbox is given our emoji font (200147), Files' picture good. The GTK picture shows the tests' app over the GTK window; repaired in the test and pushed for G7 alone.
- 2026-12-27T09:57Z In the eleventh joint branch: the thirty-ninth desktop and the emoji font (all image tests green in run 52081710318; the picture in Files looked at by the coordinator: the line with an emoji is no taller). Left: the GTK picture, taken again in run 52088767782.
- 2026-12-27T10:09Z Run 52088767782 (32781593e, play) green; the GTK picture shows both lines, the emoji whole. Seen on it, for Kit: the frame of so narrow a window cuts its five-letter title to two letters.
- 2026-12-27T10:09Z checked: All desktop elements name the new version, and the emoji font's element is in the test and development images
- 2026-12-27T10:09Z checked: On the image the emoji font is ours, by its version and checksum, and an app in a sandbox sees it too
- 2026-12-27T10:09Z checked: A line with an emoji is looked at in a picture: one of our apps, a GTK program
- 2026-12-27T10:09Z The GTK picture is looked at by the coordinator (run 52088767782, green): the emoji is whole and its line no taller. Told Kit that a narrow window's title is cut though there is room.
- 2026-12-27T10:09Z blocked: Everything is in the eleventh joint branch; its full run and the landing on main are the coordinator's.
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T14:12Z On main since 14:00Z with the eleventh joint branch (90c7e62ba); main's own run is under way.
- 2026-12-27T15:44Z checked: A full run is green and read
- 2026-12-27T15:44Z done

## Result

The emoji are ours in every development and test image: as tall as the line beside them, also in sandboxed apps.

- On `main` with the eleventh joint branch, whose own full run ended green (52119376345, all 70 jobs).
- Looked at in pictures of Files, a GTK program and the test PC.
- The download grew by about 48 MB, all of it the font.
