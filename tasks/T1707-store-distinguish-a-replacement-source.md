---
id: T1707
title: Store — Distinguish a replacement source from a catalog update offline
status: done
owner: t1448-open-builds
area: os
created: 2026-12-26
updated: 2026-12-26T20:38Z
parent: T1705
---

## Goal

D538 keeps Store search results in SQLite. T1705 found two different local catalogs with identical generated List replies. The catalog path and asked time can match across replacement. Watch covers jobs and settings. T1448 covers running builds.

The Store needs to know whether a source is still enabled and is the same one that supplied a saved result, and whether its local catalog changed. It needs a way to learn of a change while open, including after a lost connection. Keep the current build check for Install separate.

## Done when

- [x] Identify or provide the smallest supported offline check on launch and on a change. Cover disable, removal and replacement under the same name, and a catalog refresh without a source change. Report when continuity cannot be established.
- [x] Exercise two sources, equal names and timestamps across replacement, and a change during the initial read or a reconnect. Keep unchanged sources usable. Give Kit and Apps the consumer example and the cost of watching.

## Log

- 2026-12-26T15:27Z started
- 2026-12-26T15:27Z assigned: t1448-open-builds
- 2026-12-26T15:43Z Built on base/apps-sources (local, 2804f936c): each source and each catalogue has a mark, and List and Watch carry one over all. SHA-256 of what is there, so it holds over restarts and new images. The service looks once a second while watched, about 40 microseconds a look with two sources. 98 unit tests, clippy and the service check pass; the image test is not run.
- 2026-12-26T15:43Z checked: Identify or provide the smallest supported offline check on launch and on a change. Cover disable, removal and replacement under the same name, and a catalog refresh without a source change. Report when continuity cannot be established.
- 2026-12-26T15:43Z checked: Exercise two sources, equal names and timestamps across replacement, and a change during the initial read or a reconnect. Keep unchanged sources usable. Give Kit and Apps the consumer example and the cost of watching.
- 2026-12-26T15:44Z OS coordinator: written, read and accepted. Apps and Kit have the new fields and what to do with them. It lands after the joint branch, together with T1642.
- 2026-12-26T15:51Z Apps T1716 tried mayShow in the documentation with a disabled source and matching marks. It said to show the result. The decoded AppSource field is isOn, so check !now.isOn in place of the wire field. Asked OS to correct the example.
- 2026-12-26T15:56Z OS coordinator: one more change before it lands, from a question of Apps. List hands out the catalogue's own folder and no longer the link to the newest one, so what is read under one path is always of one catalogue.
- 2026-12-26T16:23Z catalogue.path is now the catalogue's own folder, from the same reading of the link as its mark; the page's example is corrected and type-checked. Each part of the source's mark, left out by hand, turns a test red. 99 unit tests and clippy pass.
- 2026-12-26T16:33Z 81f7efcfb read by the OS coordinator: a catalogue's path is now the folder of that one catalogue. Apps checked it against its own trial (T1719) and will use it.
- 2026-12-26T16:48Z Joined into the second joint branch (base/joint-2) with T1642; it lands with it.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z done

## Result

On main with the second joint branch. Its full run: 316 results, and the four that were red (our own checks of the new desktop) are green since.

The App Store can tell offline whether what it kept of a source still holds.
