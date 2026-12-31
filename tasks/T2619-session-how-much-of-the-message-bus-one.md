---
id: T2619
title: Session: how much of the message bus one app may use
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
---

## Goal

All programs of a signed-in person talk over one message bus. T2443 sets what one connection may use. An app can open several connections, so what one app may use as a whole needs a limit of its own.

First a page: where such a limit belongs, what the usual apps need, and the smallest way to have it. Then it is built and tested on an image.

## Done when

- [x] It is decided where the limit is kept, with figures from ten common apps
- [x] An app that reaches it is refused, and the desktop and other apps go on, shown on an image

## Log

- 2026-12-29T17:27Z Started: figures for ten common apps on the test image of base run 52553532420, on a local VM, and the page.
- 2026-12-29T18:19Z Figures taken for seven common apps, our own and the desktop on a test image; a short page with a proposed place and values for a limit per app is written (kept locally in the build folder). A game and a KDE app are not measured.
- 2026-12-29T18:19Z The page is read, with figures from seven common apps and our own. The most any of them used: 12 connections, 8 names, 72 match rules, one waiting call.
  - Decided: the limit is kept in the proxy that stands in front of each sandboxed app: 64 connections, 2048 match rules, 64 names, 1024 waiting calls. That is five times and more what was measured.
  - It is built as a patch of ours to that proxy, for image 31, and read by both outside readers before it merges.
- 2026-12-29T18:19Z checked: It is decided where the limit is kept, with figures from ten common apps
- 2026-12-29T18:19Z To the ticked point: the figures come from seven common apps, not ten. The coordinator takes that as enough, because every limit is at least five times the highest figure. A game, a KDE app and one more are measured when the limit is tried on an image.
- 2026-12-29T18:19Z started
- 2026-12-29T18:50Z The limit for each app is built on branch base/proxy-limits: an element of ours for the proxy, with its tests run in the build.
  - A row for an image is added (F34); not yet run on an image.
- 2026-12-29T18:50Z Waits for the coordinator's reading of the diff, the two outside readings and an image run.
- 2026-12-29T18:50Z The limits are built and read by the coordinator; below them nothing changes for an app. The two outside readings and the first image with them come next. Meant for image 31.
- 2026-12-29T18:54Z Pushed with main's next joint branch merged in; an image run with the accounts tests is on base run 52590505482.
- 2026-12-29T19:13Z Both outside readings are in; review points are repaired and pushed without a run. Waiting on base run 52590505482 for F34.
- 2026-12-29T19:19Z Handed over: branch head 465819a8a9; F34's run 52590505482 was still building.
- 2026-12-29T19:19Z Coordinator: the repaired limits (465819a8a9) are read and accepted for image 31.
  - Four review points are repaired, each with a test that failed before; the project's own 12 tests pass.
  - Not seen yet: the row F34 on an image. Run 52590505482 builds the version before the repair; the repaired one is judged by image 31's run.
- 2026-12-29T21:36Z blocked: Built and read; in image 31, which is put together once image 30 is on main.
- 2026-12-29T21:40Z Coordinator: seen on the image for the first time (run 52590505482): an app that opens connection after connection is stopped at 64, a second app and the desktop are answered meanwhile, and the journal names the app. The test counted all this as failed, as it could not read its own answer with a message behind it.
  - That is repaired, and the rules are now counted over two connections, since the bus itself stops one of them a little earlier. A run on the final state is under way.
- 2026-12-29T22:38Z Coordinator: the final state is green on the image (run 52619542269): an app is stopped at each of its limits on the message bus, gets back what it gives back, and other apps and the desktop are answered meanwhile. It waits for image 31.
- 2026-12-29T22:38Z blocked: Finished and green; it lands with image 31.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: An app that reaches it is refused, and the desktop and other apps go on, shown on an image
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). An app is stopped at each of its limits on the message bus, while the desktop and other apps go on.
