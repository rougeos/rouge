---
id: T2014
title: Canvas: a picture off screen never starts a native build unasked, and desktop-look waits for the bar
status: done
owner: t1943-canvas-paths
area: kit
created: 2026-12-27
updated: 2026-12-27T10:41Z
---

## Goal

Two small faults of the tools that draw pictures, both met while branches were looked at.

`snapshot-mac` draws a canvas entry without a window. On a branch that changes `kit/design/theme.css` no kept native module matches, and the tool then compiles one without asking. That takes minutes and gigabytes on a machine that others work on.

`desktop-look` takes its first light picture at scale 1 before the menu bar has drawn, now and then.

## Done when

- [x] A picture drawn off screen on a Mac never starts a native build by itself: it says which file made the kept modules unusable and ends, and a build is asked for by an option
- [x] A change of the theme's values alone is drawn with a kept module where that gives the same picture, or the message says why it cannot
- [x] The check desktop-look takes its first picture once the menu bar has drawn, on both scales

## Log

- 2026-12-27T09:03Z started
- 2026-12-27T09:16Z Done on kit/t2014-no-unasked-build: snapshot-mac compiles only with --build (says which files differ); of theme.css only the values core reads name a module; desktop-look waits for the bar (15 s). Unit check 59 run, 8 skipped, passed; red with var() not followed and with a name added to theme.rs. Hosted gh-52086156681 passed desktop-look (12 checks, bar check red at both scales with a bar that draws nothing). Not run: snapshot-mac itself.
- 2026-12-27T09:17Z checked: A picture drawn off screen on a Mac never starts a native build by itself: it says which file made the kept modules unusable and ends, and a build is asked for by an option
- 2026-12-27T09:17Z checked: A change of the theme's values alone is drawn with a kept module where that gives the same picture, or the message says why it cannot
- 2026-12-27T09:17Z checked: The check desktop-look takes its first picture once the menu bar has drawn, on both scales
- 2026-12-27T09:17Z Read whole and tried by the coordinator on the Mac: a changed surface color is drawn with the kept module within a second; a changed selection color is refused by name, and nothing compiles. Joined into the fortieth joint branch.
- 2026-12-27T10:41Z done

## Result

A picture drawn off screen never starts a build unasked: it names the file that made the kept modules unusable, and `--build` asks for one. A change of theme values that the module does not read is drawn with a kept module. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
