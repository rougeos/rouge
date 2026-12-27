---
id: T2020
title: Preview — Keep two opened pictures in their own windows
status: done
owner: Preview launch agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:52Z
parent: T1417
---

## Goal

D542 settles how to open a different document. Extend the private T1417 trial to accept two image requests and keep each document open when the other closes.

Use generated paths and a controlled host. Leave the live design, installation, grants and restoration unchanged. Keep any unresolved behavior separate from the two-document case.

## Done when

- [x] Exercise two distinct single-image opens through the candidate entry in both close orders. Confirm the path, identity and lifetime of each viewer, including a fresh open after a close.
- [x] Independently check how each viewer gets its display scale, commands and close event. Demonstrate what the controlled host can check and record what needs a real desktop.
- [x] Replay the candidate with the reviewed reader, check the limits and record the next step for delivery.

## Log

- 2026-12-27T09:47Z started
- 2026-12-27T09:47Z Kit returns the last reported scale outside a Window. Preview reads density before its Window, whereas CommandWindow is inside it. Checking two generated windows with separate scale, key and close events.
- 2026-12-27T09:48Z I will put the viewer below its own Kit Window and pass loading and the first size back to that Window. Each accepted request uses one opaque id for the React key, the Kit window and the launch answer.
- 2026-12-27T09:50Z The candidate and the reader from c6734c28a passed the Preview type check and all 26 local document tests.
  - Two tests need the native file opener and Linux byte names. I will check the window events and sizes separately.
- 2026-12-27T09:50Z Two 540 pt views on generated 1× and 2× displays asked for 1080 and 1080 pixels when I added just distinct window IDs to main.
  - The trial asked for 540 and 1080.\nAfter zooming each original to Actual Size and moving the first to 1.5×, it asked for 2592 and 3456.
  - Each close reached its own viewer once. The surviving viewer returned to fit at its own density in both orders.
- 2026-12-27T09:50Z Both requests arrived before the first document rendered. The real Kit launch handler returned distinct window ids and Kit answered each request with the matching root.
  - The first size for A was 1600 × 1200, for B 1300 × 2100. B became readable while A still showed loading. Closing and reopening A discarded its old late image.
  - Both close orders also kept the surviving view, image and request alive. Nine opens produced nine ids and roots, nine file closes and nine image releases. Peak two open files.
  - A controlled JS host received the exact FF path byte and used a generated backing file for it. The actual T2019 hook ran with simulated decoder and pixel storage. No display or installed launch ran.
- 2026-12-27T09:50Z checked: Exercise two distinct single-image opens through the candidate entry in both close orders. Confirm the path, identity and lifetime of each viewer, including a fresh open after a close.
- 2026-12-27T09:51Z I applied the patch to a fresh copy of c6734c28a and compared the files. I replayed both close orders and two Opens before the first render. The nine close and release counts matched.
  - With the real reader and a simulated decoder, moving B from 1× to 2× started a 1080 × 720 read for both pictures when I added window IDs alone. Reading scale inside each Window started only B. Both runs held at most two files.
  - The trial covers distinct paths opened one at a time. It makes no choice for an identical path, a batch or restoration. Check the installed grant, focus, native close and sizes on the desktop with T103 and T701.
- 2026-12-27T09:51Z checked: Replay the candidate with the reviewed reader, check the limits and record the next step for delivery.
- 2026-12-27T09:51Z With the same test ID on both viewers, Kit published commands per window. A focused key and a toolbar press each changed only their own viewer. The other viewer ignored a duplicate close, a late key and a simulated scale change for the retired window.
  - The controlled host recorded targets at the reader boundary. Actual decode size and screen assignment need a desktop check.
  - A direct Mod+W key sent no close request on either version. Preview has no Close Window shortcut or menu role. Native close controls, shortcut interception and normal exit on the last close remain unverified.
- 2026-12-27T09:51Z checked: Independently check how each viewer gets its display scale, commands and close event. Demonstrate what the controlled host can check and record what needs a real desktop.
- 2026-12-27T09:52Z done

## Result

The private two-window trial kept each picture open when the other closed. An old image arriving after a close and reopen was discarded. All nine files closed and all nine images were released once.

Moving one viewer between simulated displays triggered a larger read only for that viewer. The comparison with window IDs alone triggered two.

The installed desktop still needs checks for focus, placement, Close Window and exit after the last close. T103 and T701 cover delivery.
