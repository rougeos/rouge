---
id: T1528
title: Compositor: a wallpaper that the person chooses
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T07:13Z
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
