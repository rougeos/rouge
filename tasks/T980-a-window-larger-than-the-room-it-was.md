---
id: T980
title: A window larger than the room it was told shrinks when the keyboard leaves it
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

On our compositor an app's window that is larger than the room it was told loses the excess when the keyboard leaves it, at any scale. The person did nothing to its size.

Seen by reading, while T956 was repaired. The compositor tells a window its room (the usable part of the screen less 8 points at each end). A message that gives no size, such as the one that says the window is no longer active, leaves the size to the app. Our renderer then holds the window to that room again, not only when it opens.

How to see it: a screen of 1200 by 800, an app's window asked by its own code to be 1195 wide, then a press on the desktop. By reading, it ends 1184 wide.

## Done when

- [x] It is shown with the framework's own app, and who does it is known
- [x] A window keeps the size it has when a message without a size comes; a check sees it and fails without the repair

## Log

- 2026-12-23T19:05Z A trial with the framework's own app is running on the compositor as it is, on the branch of T956, for which built modules exist (gh-51414381042). Four cases: made larger than its room by its own code, made smaller (the control), made smaller by its own code after a person had resized it, and opened larger than its room.
- 2026-12-23T19:10Z Shown with the framework's own app (gh-51414381042, arm64). A window its code makes 1195 wide is 1184 wide after a press on the desktop, and stays so when the keyboard is back. One made 800 by 600 keeps its size.
  - It is the renderer: it holds the window to its room at every message that gives no size. The repair is to hold it only when a room is told that it has not been held to yet: as it opens, and when the room changes. It goes to the coordinator as a proposed renderer patch, with a check in the framework's window-size part.
  - A second fault came up in the same trial, the compositor's, and gets its own task: a size a person gave the window comes back after the app has chosen another.
- 2026-12-23T19:12Z The renderer's change is written as a proposed patch, wayland-bounds-held-to-once.patch, against the pin ebdc7cf0 (51e2c78d5 on kit/d-window-keeps-size): a room is held to when it is told, not at every message without a size. One job compiles the framework as pinned, where the new line must fail, and with the patch, where it must pass: gh-51415848365.
- 2026-12-23T19:49Z Proved on a hosted arm64 runner (gh-51415848365). With the renderer as pinned, our app's window of 1595 goes to 1584 when the keyboard leaves it, and room-held-once fails. With the proposed patch it stays, and window-size, content-size, first-content and settled pass: 119 lines, none red.
  - The patch is kit/patches/rune/proposed/wayland-bounds-held-to-once.patch, against the fork's ebdc7cf0. It is not in the pin: until it is, room-held-once is red, so commit 51e2c78d5 lands with the pin that has it.
  - Not run: x86_64, a GPU painter, and the whole behaviour suite on the patched renderer.
- 2026-12-23T19:49Z checked: It is shown with the framework's own app, and who does it is known
- 2026-12-23T19:49Z checked: A window keeps the size it has when a message without a size comes; a check sees it and fails without the repair
- 2026-12-23T21:29Z In the fifth joint tree (ad3cc006b on kit/joint-e0), with its check. Nothing is left to do here but the landing of that tree, which is the coordinator's.
- 2026-12-23T22:44Z done
- 2026-12-23T22:44Z The fifth tree's kit run 51443097444: window-size.ours.room-held-once and own-after-person pass on arm64; the x86_64 half's lines are read with it.
- 2026-12-23T22:44Z The fifth tree's kit run 51443097444: this task's line (window-size.ours.room-held-once) passes on arm64, and so do the other 54 lines on a window's size there.
  - On x86_64 it is not judged: our compositor is not built in that half of the workflow, so window-size.ours and content-size.ours are skipped there by design (T437). This replaces what the entry before this one says of x86_64.

## Result

On main in d2ce58385: a window its app made larger keeps its size when the keyboard leaves it; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
