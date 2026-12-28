---
id: T1528
title: Compositor: a wallpaper that the person chooses
status: in-progress
owner: t1528-wallpaper
area: kit
created: 2026-12-25
updated: 2026-12-28T15:50Z
---

## Goal

The desktop draws its wallpaper itself since T810: a gradient, with no program of its own. The person cannot choose a picture yet.

This is the second part of T810's design: the picture they choose goes through the painter and the picture helper, and the compositor shows the result as it shows the gradient today.

It waits for the setting that chooses it, which comes with the Settings app's design (T372).

## Done when

- [ ] The person chooses a picture in Settings, and the desktop shows it at once, sharp on every scale, filling the screen without stretching
- [ ] The blur behind windows and the wallpaper's tint read the chosen picture
- [ ] A picture that cannot be read, or that has gone, leaves the gradient and says so in the log; it never stops the desktop
- [ ] The picture is decoded outside the compositor, by the picture helper; what it costs in memory is measured

## Log

- 2026-12-28T15:44Z assigned: t1528-wallpaper
- 2026-12-28T15:44Z started
- 2026-12-28T15:49Z The plan is with the coordinator: the choice in a file of the desktop's settings, a copy of the picture made at the choice, the picture helper started by the compositor, and the decoded pixels kept for the next sign-in.
  - Two points wait for an answer; the rest goes on.
- 2026-12-28T15:50Z The coordinator approved the plan with one cut: the first step keeps no decoded pixels between sessions. The copy is decoded at the session's start, and that time is measured for usual photos beside the time to the opening's first frame.
