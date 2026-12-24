---
id: T811
title: React: a picture's bytes go too early for an off-screen picture, and stay after the last window has closed
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T15:00Z
---

## Goal

Two findings from T736, both about an image given as bytes. The bytes cross to the backend once, under a number, and are dropped once no element uses them.

1. **Too early.** An off-screen picture's tree is unmounted as soon as its operations are made. The backend looks the bytes up by number only when it draws, on another thread. From reading the code, a drop that comes first leaves the image blank. This was not tried yet, and is tried first.

2. **Too late.** A removed image's bytes are dropped with the next batch. An app whose last window has closed sends none, so it keeps them until it opens a window again.

The kit coordinator's order (#5690): the first, then T806, then the second.

## Done when

- [x] An app without a window holds no picture's bytes once its last window has closed, with no timer; a test fails without the repair

## Log

- 2026-12-23T12:28Z Finding 1 is not a fault, and I was wrong to report it as one. An off-screen picture does not draw image elements at all yet: docs/pictures.md lists it under "Not yet".
  - The code agrees: the image is asked for only after its first layout and decoded on another thread, and the picture is painted within a few frames without waiting for it. So dropping the bytes early changes nothing today.
  - Items 1 and 2 fall away until pictures draw images. They are left unticked: no test was written.
  - Item 3, the bytes kept after the last window has closed, stands. It comes after T806.
- 2026-12-23T12:47Z Items 1 and 2 are struck by the coordinator: the blank off-screen picture was not a fault of the bytes (T736's agent traced it). Item 3 stands: an app without a window must hold no picture's bytes.
- 2026-12-23T12:49Z started
- 2026-12-23T13:05Z Repaired and pushed: b42df0010 on kit/t811-picture-bytes, on top of T736 with main merged in.
  - React gives a removed picture back some turns after its batch has gone, so its bytes waited for a batch that an app without a window never sends. They are now dropped then, or with the batch where it is still to go. No timer.
  - Checked:
  - A window with a picture is closed: one batch, no bytes left, then the collection at rest (new case in release.test.mjs; it fails without the repair).
  - image-bytes.test.mjs no longer sends a second batch, nor waits by the clock, and checks at every drop that no element of the host names those bytes. Dropping them always at once fails it.
  - 1,600 random updates: nothing dropped while still named, nothing left at the end.
  - Type check, and the package's suite, 90 of 90. Under load on Linux, image-bytes and release passed 100 of 100 each.
  - Not checked: an app with a window.
- 2026-12-23T13:05Z checked: An app without a window holds no picture's bytes once its last window has closed, with no timer; a test fails without the repair
- 2026-12-23T14:29Z In the joint runs since 1223t, together with T736 and T806. Not on main yet.
  - In run 1223y (51351437019), so far, the macOS job and arm64's unit tests pass; the rest is still running.
- 2026-12-23T15:00Z done

## Result

On main as 93f8d278a, with T736. Run 51347768497, green on arm64, x86_64 and macOS, read by the coordinator; main equals the tested tree.
