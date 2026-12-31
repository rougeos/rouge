---
id: T2024
title: Title bar: a title uses the free room of a narrow window before it is cut
status: done
owner: t2024-narrow-title
area: kit
created: 2026-12-27
updated: 2026-12-27T14:15Z
parent: T828
---

## Goal

A narrow window of another maker's app, 160 points wide, is called "Emoji". Our title bar shows "En", faded out, with about 75 points free to its right.

The room that the window's buttons take on the left is kept free on the right too, so that the title is centered in the window. In a narrow window that leaves almost nothing.

The title stays centered while it fits so. When it does not, it moves toward the free side first, and is cut only when that is not enough.

Seen by the base team on the image with the thirty-ninth version.

## Done when

- [x] In a narrow window a title that does not fit centered stands right after the window's buttons and uses the room up to the edge; it is cut only when that is too little
- [x] The same in the compositor's title bar for other makers' windows and in the library's own window frame
- [x] A check at a width where the old rule cuts and the new one does not, seen red first

## Log

- 2026-12-27T10:52Z assigned: t2024-narrow-title
- 2026-12-27T10:52Z started
- 2026-12-27T10:54Z Change and checks committed and pushed; next one hosted job per architecture, with the faults put back.
- 2026-12-27T11:45Z Handed in at 2514f7fee on kit/t2024-narrow-title. The compositor's bar is done and checked on arm64 and x86_64.
  - Our own window frame is not changed: it still cuts a title in a narrow window (its two empty spacers keep their 12-point gaps), and fades a long title a few points early. The numbers are with kit-coordinator.
- 2026-12-27T11:45Z checked: In a narrow window a title that does not fit centered stands right after the window's buttons and uses the room up to the edge; it is cut only when that is too little
- 2026-12-27T11:45Z checked: A check at a width where the old rule cuts and the new one does not, seen red first
- 2026-12-27T11:48Z Frame repair committed (c83ea026f): one rule in WindowTitleRow, used by the frame and the painter, with a new behaviour part title-room. Checking it in a hosted job with the old layout and other faults put back.
- 2026-12-27T12:08Z Frame checks done: title-room 16/0 at both scales; the old frame, a shrinking title and a 52-point balance each seen red; wide frames unchanged in 24 pictures. One more job renders the painter's canvas page.
- 2026-12-27T12:13Z Frame half handed in at ae29ae4fc: title-room 16/0, faults seen red, wide frames unchanged, canvas looked at. Waiting for kit-coordinator's full workflow and landing.
- 2026-12-27T12:13Z checked: The same in the compositor's title bar for other makers' windows and in the library's own window frame
- 2026-12-27T12:14Z Both halves are read and joined into the forty-first version. The picture of a window 160 wide shows the whole "Emoji" where "En" stood, in light and dark.
- 2026-12-27T14:15Z done

## Result

On main in the forty-first version (d1042e094): in a narrow window a title that does not fit centered stands right after the window's buttons and uses the room up to the edge, in our own windows and in the bar the desktop draws for others.
