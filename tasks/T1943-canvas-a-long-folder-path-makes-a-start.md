---
id: T1943
title: Canvas: a long folder path makes a start wait 50 seconds and fail
status: done
owner: t1943-canvas-paths
area: kit
created: 2026-12-27
updated: 2026-12-27T10:41Z
---

## Goal

An off-screen drawing started from a folder with a long path drew its first picture and then stood still until its time ran out. The same entry from a shorter path took 0.6 s (seen by Apps, T775).

The path of the socket through which the drawing is asked was 106 characters. The system allows 104 on a Mac and 108 on Linux.

Work folders of agents are long, so this comes back. The socket needs a short path of its own whatever the folder is, inside the project's build folder.

## Done when

- [x] A preview or an off-screen drawing whose folder has a long path starts as quickly as any other, seen with a path over 120 characters
- [x] A socket that cannot be opened ends the start at once, with the reason and the path's length

## Log

- 2026-12-27T08:17Z assigned: t1943-canvas-paths
- 2026-12-27T08:17Z started
- 2026-12-27T08:18Z Plan sent: a short socket folder helper in canvas/node, end at once on the app's inspect-socket line, no Rust change.
- 2026-12-27T08:21Z Commits 402218e0b (T1943) and bc7e8f46d (T1890) on kit/t1943-canvas-paths. Hosted jobs started: gh-52080733528 (arm64), gh-52080739680 (x86_64).
- 2026-12-27T08:32Z Verified on arm64 and x86_64: gh-52080733528, gh-52080739680 (PASS: 0 failed; faults seen red) and, with folders of 142 to 147 characters and the window canvas, gh-52081655242, gh-52081662661 (PASS: 0 failed). Ready for review.
- 2026-12-27T08:32Z checked: A preview or an off-screen drawing whose folder has a long path starts as quickly as any other, seen with a path over 120 characters
- 2026-12-27T08:32Z checked: A socket that cannot be opened ends the start at once, with the reason and the path's length
- 2026-12-27T08:33Z Read whole, right, and joined as the third piece of the fortieth. Tried by the coordinator on the Mac from a work folder of over 117 characters: with the repair the off-screen drawing ends well in 7 s, without it the start fails after 11 s.
- 2026-12-27T10:41Z done

## Result

A preview or a drawing off screen starts as quickly from a folder with a long path as from any other, and a socket that cannot be opened ends the start at once with the reason. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
