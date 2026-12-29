---
id: T2504
title: Compositor: a window that jumps to another screen is not known there until something draws again
status: done
owner: t2390-dock-windows
area: kit
created: 2026-12-29
updated: 2026-12-29T03:19Z
parent: T1116
---

## Goal

A window that is moved to another screen in one step, and minimized then, has its fade and its small picture in the dock, as one that is dragged there.

Seen in a check of T2464, where the processor draws and not with OpenGL: the window goes at once, and the dock shows its app's icon. The compositor says of it that the last frame did not show it.

A drag in steps is right. A shortcut or a menu's line that moves a window in one step may meet it.

First the cause: which screen a surface is counted to after a jump, and whether its app is told of its frames at the right pace meanwhile.

## Done when

- [x] The cause is known, with a check that shows it
- [x] A window that jumps to another screen and is minimized there has its fade and its small picture, on both renderers
- [x] Its app is told of its frames by the screen that it is on

## Log

- 2026-12-29T01:08Z started
- 2026-12-29T01:08Z The cause, by reading: the new screen draws first, and the library still holds what the old one last showed of the window, at the same size, so it stays with the old one. That one's next pass then finds it gone, and it is no screen's until something draws again.
  - The repair: what a screen showed of a window that has left it counts no more as soon as another screen draws it. On kit/t2504-jump, with a check that jumps both ways.
  - Running: gh-52422687452, with the fault put back at its end.
- 2026-12-29T01:43Z Proven (gh-52426143459): without the repair the window has no picture in 3 of 3 crossings, on both renderers; with it, always.
  - It happens when the whole crossing lies between two refreshes and the new screen's refresh comes first.
  - Its app's frames do not suffer, against what was thought at first: ten frames take 151 to 171 ms after it, without the repair. So there is no line on them.
- 2026-12-29T02:03Z Handed in for the 68th: kit/t2504-jump, 588f6ec198, green on both processors with the fault seen red on both renderers (gh-52427355476, gh-52427375342).
- 2026-12-29T02:05Z Read by the coordinator and joined into the desktop's 68th build (branch head 588f6ec198).
- 2026-12-29T02:05Z blocked: Done; waits for the landing of the desktop's 68th build alone.
- 2026-12-29T03:18Z checked: The cause is known, with a check that shows it
- 2026-12-29T03:19Z checked: A window that jumps to another screen and is minimized there has its fade and its small picture, on both renderers
- 2026-12-29T03:19Z checked: Its app is told of its frames by the screen that it is on
- 2026-12-29T03:19Z done

## Result

A window that jumped to another screen and is minimized there has its fade and its small picture, and its app is told of its frames by that screen.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
