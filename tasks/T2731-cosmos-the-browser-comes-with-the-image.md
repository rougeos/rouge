---
id: T2731
title: Cosmos, the browser, comes with the image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
parent: T2728
---

## Goal

The browser is part of the computer the owner wants to work on, on the laptop's processor and on a PC. It comes with the system as Software does, in the image's own installation, because our Flatpak starts one of our own ids from there and from nowhere else.

What is there already: Software's recipe (T2397), the web engine as a package of its own (T1662), and Cosmos's package details from Apps (T503). What is missing is Cosmos's own element, its list of permissions, and the engine beside it on the image.

## Done when

- [x] Cosmos is on a test image for both processors, built from our source, and its whole list of permissions is written out and checked: a window, the graphics card, sound, the network, and nothing more
- [ ] Opened from the launcher on an image, it shows a real page from the network, on both processors
- [x] The web engine that it uses is found beside it, and what both add to the image is measured

## Log

- 2026-12-30T05:50Z started
- 2026-12-30T05:52Z Measured for a PC's processor: the web engine takes 388 MB on the disk and 165 MB of the download. The image's part is being built; the browser's own package details come from Apps and Kit.
- 2026-12-30T05:57Z Comes with image 33: the desktop's 80th build holds the engine, the network permission and the browser's package together. The protection of pages is T2732, and until it is in, the browser is for test images and local pages only.
- 2026-12-30T06:05Z Branch: Cosmos and the engine in the TEST image's installation, rights list and image row written. Not built yet. Engine on x86_64: 388 MB on disk, 165 MB compressed.
- 2026-12-30T06:10Z Decided by the lead coordinator (D570): the development image may carry the ready-made engine until our own is built, a product image never does. An image with the browser goes to its first trial.
- 2026-12-30T06:20Z Pushed base/cosmos-app for a trial run of the image test, x86_64 and arm64. Nothing is built from it yet. arm64 engine package is built.
- 2026-12-30T06:20Z Engine on arm64: 397 MB on disk, 166 MB compressed. The trial run's result is waited for.
- 2026-12-30T06:34Z A page cannot get the microphone in Cosmos today: the engine refuses the page's request, so no question appears. Sound stays.
- 2026-12-30T06:35Z The image's check judges right in a rehearsal with six made-up faults: each turns the right lines red. On an image it has not been seen red yet. The trial run on both processors is going. A page cannot use the microphone yet; that is a task for the web view.
- 2026-12-30T09:14Z The trial run on x86_64 is read: G7 is the only red test, with six checks.
  - Two are the test's stand-in catalogue for Software, and three are the test's page server on the wrong loopback. The apps team has a repair for both, tried on arm64.
  - One is ours: the browser is not yet on the list of apps that get no folder of the person's. Repaired and run again on both processors.
- 2026-12-30T09:16Z A correction to the entry on the trial run: the browser had no folder of the person's. The check failed for the two style files, read only, that every app is given. The repair is the same: its line in the list of apps that get no folder takes these away too.
- 2026-12-30T09:19Z Three faults of the first trial repaired: the test's page server, Software's stand-in source, and the folder list. A second trial runs, x86_64 and arm64.
- 2026-12-30T09:19Z The second trial run is going, with the apps team's repair of the test and the browser on the list of apps that get no folder. The first trial has shown the page's check red: the page did not load, and the check said so.
  - Size so far: the image grows by about 150 MB compressed, Software included.
- 2026-12-30T10:13Z Desktop build 80, with Cosmos and the web engine's page work, is on main (2ccd649152). Image 33 takes it; the second trial's run and the check on the M1's kind of processor still decide.
- 2026-12-30T10:36Z The second trial (52719733925) is read. The browser works on the image: the first page loads, a page asked for without a network is not shown from somewhere else, and with the network back it loads. It has no folder of the person's.
  - Red is one check, and it is Software's: it opens, and says that it could not read its sources. That is looked for in T516.
- 2026-12-30T10:40Z Second trial, x86_64: Cosmos opens and shows the test's page, gets nothing without a network, and gets the page with it again. The move to the desktop's 80th build is prepared, not yet built.
- 2026-12-30T10:41Z The move to desktop build 80 is prepared. The test image grows by about 140 MB compressed (390 to 400 MB unpacked) with Software, the browser and its engine.
  - Two things a person would notice are with the apps' team: after a page fails to load the address field is empty, and the error page is the engine's own.
- 2026-12-30T15:22Z Preparing the next desktop pin move as a local commit, on the desktop's candidate; the last step is a swap to the final commit.
- 2026-12-30T15:26Z The pin move to the desktop's 81st candidate is a local commit; the two changed crate pins fetch. Not pushed or built; the swap to the final commit remains.
- 2026-12-30T15:59Z In image 33, whose full run goes since 16:01Z (52786450312).
- 2026-12-31T04:34Z checked: Cosmos is on a test image for both processors, built from our source, and its whole list of permissions is written out and checked: a window, the graphics card, sound, the network, and nothing more
- 2026-12-31T04:34Z checked: The web engine that it uses is found beside it, and what both add to the image is measured
