---
id: T668
title: Kit — Initial window size from the document being opened
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T07:02Z
parent: T643
---

## Goal

The owner in T643, 2026-12-23 UTC

“Also, I think the default should be that the window opens at the exact size of the image, except for content under the window min size (in which case we see space around).”

A new Preview window should fit an 864 × 540 picture plus the toolbar. A 320 × 200 picture in a window with a 500 × 320 minimum should have space around it. WindowFrame sizes a canvas sample. The installed app has fixed startup defaults in T561.

Please advise on requesting a size for a newly opened document and keeping the window on screen. T565 covers restoring a window.

## Done when

- [ ] Agree with Apps how to request the initial content size before the first presentation. Explain display scale, the work area, window chrome and when a restored size wins.
- [ ] Demonstrate normal, very small and oversized pictures, a second document, and a restored window. Check the desktop launcher and an already running app.
