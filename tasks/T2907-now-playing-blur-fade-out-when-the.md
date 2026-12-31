---
id: T2907
title: Now playing: blur-fade out when the playing app leaves instead of disappearing instantly
status: in-progress
owner: t2907-now-playing-exit
area: kit
created: 2026-12-31
updated: 2026-12-31T11:31Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T555
---

## Goal

When a music/media app quits or disappears from MPRIS while playing, the Now Playing indicator in the menu bar disappears instantaneously instead of blur-fading out smoothly the way it blur-fades in.

Owner, 2026-12-31 (M1 Air on Image 34):

Bug: when an app playing music leaves, the now playing state disappears instantly, instant of blurfading out like it appears.

Keep the last track's visual content mounted briefly during the exit transition so it blur-fades out symmetrically to its entrance (and respects Reduce Motion), rather than unmounting immediately when the MPRIS player vanishes.

## Choice

Which music app was it when Now Playing vanished at once, and how did you quit it?

We could not make it happen. In our tests the item fades out when a player quits, crashes or stops, also with the real Sonora.

One thing does cause exactly what you saw: if the computer stalls for about a quarter of a second just as the item starts to fade, the rest of the fade is skipped. Your answer tells us where to look for such a stall.

1. Sonora, quit with the keyboard or its menu
2. Spotifast, quit with the keyboard or its menu
3. Quit from the dock
4. A browser tab or another app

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
- 2026-12-31T11:30Z Second round done, under our compositor on arm64 (one-off hosted runs; no source change, nothing to repair by a red check).
  - The released Sonora 0.55.2 (not its Flatpak): Control-Q and a kill make its window and bus name go within a few ms, with no Stopped or emptied details first, and the item fades; its close button leaves it playing in the tray, and the item rightly stays.
  - One weakness, not repaired: a single late frame right after the exit's first frame moves it on by up to 250 ms, longer than this item's whole exit, so a hold of 250 ms or more there makes it vanish at once. A stop of the whole program before the player goes does not.
  - The owner's case is still not reproduced.
- 2026-12-31T11:31Z asked: Which music app was it when Now Playing vanished at once, and how did you quit it? We could not make it happen. In our tests the item fades out when a player quits, crashes or stops, also with the real Sonora. One thing does cause exactly what you saw: if the computer stalls for about a quarter of a second just as the item starts to fade, the rest of the fade is skipped. Your answer tells us where to look for such a stall. (1: Sonora, quit with the keyboard or its menu; 2: Spotifast, quit with the keyboard or its menu; 3: Quit from the dock; 4: A browser tab or another app)
- 2026-12-31T11:31Z Read by the coordinator. The weakness is in the renderer: one late frame moves an animation on by up to 250 ms. It is looked at when the renderer is next updated, or earlier if the owner's answer points to it.
