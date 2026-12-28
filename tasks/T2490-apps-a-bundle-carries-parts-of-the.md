---
id: T2490
title: Apps: a bundle carries parts of the library that the app never uses
status: in-progress
owner: t2418-web-door
area: kit
created: 2026-12-28
updated: 2026-12-28T22:37Z
---

## Goal

A window with one button ships 358 KB of JavaScript. The list, the table, the sidebar, the icon grid and the drawn icons of files and folders are in it, and nothing of them is used.

With `"sideEffects": false` in our packages' `package.json` the same app is 212 KB, and the test app that uses ten controls goes from 409 KB to 340 KB (2026-12-28, the tree of the 67th build).

The bundler keeps a module that is not used when it may do something by being imported. Most of ours only declare components. Some may not: a font, a language, a registration. Those are to be found first and named as exceptions.

It is read, compiled and kept in memory by every app at every start, so it is worth measuring there too.

## Done when

- [ ] An app that uses one button ships no list, table, sidebar or icon drawing: its bundle's size before and after is in the log, and a test holds it
- [ ] Every module that does something only by being imported is listed as such, found by reading and not by trial alone
- [ ] Our own apps and the desktop's pieces start and pass their checks with the smaller bundles, on both processors and on macOS
- [ ] The time from a start to the first frame and the memory at rest are measured before and after for a small app and for Files

## Log

- 2026-12-28T22:34Z started
- 2026-12-28T22:37Z Read every module of our packages: none does something only by being imported (two top-level loops in react/src/reconciler.ts fill its own object; CSS files are read by the style compiler). kit/t2490-side-effects 234f65d334 marks 13 packages (style keeps *.css) with a test. Measuring before and after on gh-52400597355.
