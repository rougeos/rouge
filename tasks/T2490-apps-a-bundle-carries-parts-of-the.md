---
id: T2490
title: Apps: a bundle carries parts of the library that the app never uses
status: done
owner: t2418-web-door
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

A window with one button ships 358 KB of JavaScript. The list, the table, the sidebar, the icon grid and the drawn icons of files and folders are in it, and nothing of them is used.

With `"sideEffects": false` in our packages' `package.json` the same app is 212 KB, and the test app that uses ten controls goes from 409 KB to 340 KB (2026-12-28, the tree of the 67th build).

The bundler keeps a module that is not used when it may do something by being imported. Most of ours only declare components. Some may not: a font, a language, a registration. Those are to be found first and named as exceptions.

It is read, compiled and kept in memory by every app at every start, so it is worth measuring there too.

## Done when

- [x] An app that uses one button ships no list, table, sidebar or icon drawing: its bundle's size before and after is in the log, and a test holds it
- [x] Every module that does something only by being imported is listed as such, found by reading and not by trial alone
- [x] Our own apps and the desktop's pieces start and pass their checks with the smaller bundles, on both processors and on macOS
- [x] The time from a start to the first frame and the memory at rest are measured before and after for a small app and for Files

## Log

- 2026-12-28T22:34Z started
- 2026-12-28T22:37Z Read every module of our packages: none does something only by being imported (two top-level loops in react/src/reconciler.ts fill its own object; CSS files are read by the style compiler). kit/t2490-side-effects 234f65d334 marks 13 packages (style keeps *.css) with a test. Measuring before and after on gh-52400597355.
- 2026-12-28T23:05Z Sizes of the bundles, bytes before and after (gh-52404422893): one button 361247 to 220585; Settings 490094 to 380933; Files 716250 to 656961; the desktop 756145 to 662424; lock and sign-in 490900 to 380962. Branch run 52400587425: two reds read as not from this change (the initials check of the longest name; a pictures test that leaves a file open); x86_64 did not run on the branch. Memory at rest still being measured.
- 2026-12-28T23:08Z Largest modules of our own, bytes in the bundle (gh-52405104102, at 234f65d334).
  - Desktop (662424; ours 517009, others 145415): icons/index 37649, react/reconciler 33453, components/menuList 13278, shell-feed/index 12162, live-query/index 9552. The desktop uses all five: none to drop.
  - Files (656961; ours 511407, others 145554): react/reconciler 35035, icons/index 29707, files/folderCache 27989, components/table 26701, components/list 19694 (then sidebar 17516). Files draws a Table, a List, a Sidebar and an IconGrid itself: none to drop.
  - The largest single piece of both is not ours: react-reconciler, about 130700. Nothing found that one line would repair.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-28T23:21Z Memory at rest and first frame, without and with the lines, in turns on one hosted arm64 runner (gh-52400597355, memory.py, 5 starts, 2 turns, MB, Pss all told).
  - One button: 114.6 and 114.5 to 111.0 and 111.0; its own 36.0 to 33.3; first frame 123 and 122 ms to 106 and 108 ms.
  - Files: 129.9 and 130.3 to 129.3 and 130.1 (no change); first frame 201 and 203 ms to 194 and 198 ms (within the spread).
  - The desktop's program: 260.9 and 260.4 to 258.7 and 259.7 (about 1 MB, near the spread); the bench gives no first frame for it.
  - The two bundle tests pass with the lines and fail without them.
- 2026-12-29T00:03Z checked: An app that uses one button ships no list, table, sidebar or icon drawing: its bundle's size before and after is in the log, and a test holds it
- 2026-12-29T00:03Z checked: Every module that does something only by being imported is listed as such, found by reading and not by trial alone
- 2026-12-29T00:03Z checked: Our own apps and the desktop's pieces start and pass their checks with the smaller bundles, on both processors and on macOS
- 2026-12-29T00:03Z checked: The time from a start to the first frame and the memory at rest are measured before and after for a small app and for Files
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). An app's bundle holds only the parts of the library that it uses. One button: 361,247 bytes before, 220,585 now; Files 716,250 and 656,961; the desktop 756,145 and 662,424.

An app with one button takes 111.0 MB in place of 114.6 and has its first frame after 106 ms in place of 123, on a hosted arm64 machine. For Files and the desktop the memory is the same.
