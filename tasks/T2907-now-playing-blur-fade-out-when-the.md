---
id: T2907
title: Now playing: blur-fade out when the playing app leaves instead of disappearing instantly
status: in-progress
owner: t2907-now-playing-exit
area: kit
created: 2026-12-31
updated: 2026-12-31T10:39Z
parent: T555
---

## Goal

When a music/media app quits or disappears from MPRIS while playing, the Now Playing indicator in the menu bar disappears instantaneously instead of blur-fading out smoothly the way it blur-fades in.

Owner, 2026-12-31 (M1 Air on Image 34):

Bug: when an app playing music leaves, the now playing state disappears instantly, instant of blurfading out like it appears.

Keep the last track's visual content mounted briefly during the exit transition so it blur-fades out symmetrically to its entrance (and respects Reduce Motion), rather than unmounting immediately when the MPRIS player vanishes.

## Done when

- [ ] When the active MPRIS player leaves/exits while Now Playing is visible, the Now Playing indicator blur-fades out smoothly (matching its blur-fade entrance) instead of disappearing in one frame.
- [ ] Reduced motion still fades cleanly without blur; verified with a red-before-fix menu-bar animation check on both architectures and landed on main.

## Log

- 2026-12-31T09:32Z assigned: t2907-now-playing-exit
- 2026-12-31T09:33Z started
- 2026-12-31T09:33Z A check that reads the item's way out frame by frame is on the branch; its run without any repair is on.
- 2026-12-31T10:10Z Not reproduced: under the test compositor the item already fades when its player quits, crashes or says stopped, with reduced motion too, on both processors (runs 52943162140, 52943185331). The branch adds those checks and no repair.
  - Still open: it may come from the real computer (our compositor, the real app, a busy desktop as an app closes). Next: watch the frames of a quit on the M1, and learn which app it was.
- 2026-12-31T10:39Z Second round, under our compositor (one-off hosted runs, arm64; nothing changed in the source).
  - The real desktop program's item, with a stand-in player: it fades (16 frames over about 240 ms) when the player quits, crashes, empties its details first, or stops with none; the same at image 34's pin and at joint-85.
  - A 400 ms hold of the drawing right after the first leaving frame drops the rest of the exit; a whole-program stop before the player goes does not.
  - Next: the same with the released Sonora, and the smallest example of the hold.
