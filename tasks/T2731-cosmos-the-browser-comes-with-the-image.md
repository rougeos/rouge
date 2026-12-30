---
id: T2731
title: Cosmos, the browser, comes with the image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T06:35Z
parent: T2728
---

## Goal

The browser is part of the computer the owner wants to work on, on the laptop's processor and on a PC. It comes with the system as Software does, in the image's own installation, because our Flatpak starts one of our own ids from there and from nowhere else.

What is there already: Software's recipe (T2397), the web engine as a package of its own (T1662), and Cosmos's package details from Apps (T503). What is missing is Cosmos's own element, its list of permissions, and the engine beside it on the image.

## Done when

- [ ] Cosmos is on a test image for both processors, built from our source, and its whole list of permissions is written out and checked: a window, the graphics card, sound, the network, and nothing more
- [ ] Opened from the launcher on an image, it shows a real page from the network, on both processors
- [ ] The web engine that it uses is found beside it, and what both add to the image is measured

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
