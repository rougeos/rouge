---
id: T811
title: React: a picture's bytes go too early for an off-screen picture, and stay after the last window has closed
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T12:49Z
---

## Goal

Two findings from T736, both about an image given as bytes. The bytes cross to the backend once, under a number, and are dropped once no element uses them.

1. **Too early.** An off-screen picture's tree is unmounted as soon as its operations are made. The backend looks the bytes up by number only when it draws, on another thread. From reading the code, a drop that comes first leaves the image blank. This was not tried yet, and is tried first.

2. **Too late.** A removed image's bytes are dropped with the next batch. An app whose last window has closed sends none, so it keeps them until it opens a window again.

The kit coordinator's order (#5690): the first, then T806, then the second.

## Done when

- [ ] An app without a window holds no picture's bytes once its last window has closed, with no timer; a test fails without the repair

## Log

- 2026-12-23T12:28Z Finding 1 is not a fault, and I was wrong to report it as one. An off-screen picture does not draw image elements at all yet: docs/pictures.md lists it under "Not yet".
  - The code agrees: the image is asked for only after its first layout and decoded on another thread, and the picture is painted within a few frames without waiting for it. So dropping the bytes early changes nothing today.
  - Items 1 and 2 fall away until pictures draw images. They are left unticked: no test was written.
  - Item 3, the bytes kept after the last window has closed, stands. It comes after T806.
- 2026-12-23T12:47Z Items 1 and 2 are struck by the coordinator: the blank off-screen picture was not a fault of the bytes (T736's agent traced it). Item 3 stands: an app without a window must hold no picture's bytes.
- 2026-12-23T12:49Z started
