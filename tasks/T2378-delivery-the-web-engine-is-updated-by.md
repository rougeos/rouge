---
id: T2378
title: Delivery: the web engine is updated by the service itself, shown on an image
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-30T14:39Z
parent: T1662
---

## Goal

A person never has to update the web engine by hand. The apps service fetches a new one by itself, and the next start of an app uses it.

The unit tests of the service say so with stand-ins. The delivery test on an image (DL8) updates the engine with flatpak's own command, not through the service.

This task shows it on an image: a new engine is published in the test's source, nobody presses anything, and the service fetches it.

## Done when

- [x] On an image, the apps service fetches a newer web engine by itself while an app with a web view is open; the app keeps its files, and its next start has the new engine.
- [x] The same row is red once with the service's own update of the engine left out.

## Log

- 2026-12-29T18:54Z started
- 2026-12-29T19:03Z Row DL10 written (branch base/engine-row); on trial on a hosted runner, once as is and once with the service's updates turned off.
- 2026-12-29T19:38Z Hosted trial on base run 52568480452's image: DL10 passes (the round put the engine off while somebody was there, then fetched it 61 s after nobody was, the app open). With the service's updates turned off DL10 is red.
- 2026-12-29T19:38Z checked: On an image, the apps service fetches a newer web engine by itself while an app with a web view is open; the app keeps its files, and its next start has the new engine.
- 2026-12-29T19:38Z checked: The same row is red once with the service's own update of the engine left out.
- 2026-12-29T19:50Z Coordinator: the row DL10 is read and accepted for image 31 (base/engine-row 5ae770a77d). A newer web engine is fetched without anybody asking for it, once nobody is at the computer. An open app keeps its old files, and its next start has the new engine. Seen green on a virtual machine, and red with the updates off.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:36Z Image 31 has gone out for its full run, after every local check passed.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392).
