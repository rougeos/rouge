---
id: T2949
title: Appearance can follow the wallpaper or keep a chosen accent
status: in-progress
owner: t2949-match-wallpaper
area: kit
created: 2026-12-31
updated: 2026-12-31T14:16Z
parent: T497
---

## Goal

The approved Personal setup screen has a Match Wallpaper switch. Pick Sunset, then Glacier. Orange should become blue when matching is on. Turn matching off and pick Sunset again. Blue should stay blue.

Kit exposes the accent color and the path of a wallpaper copy. Apps needs to distinguish matching from a manual choice even when their colors are identical, including after reopening setup or changing the wallpaper in Settings.

## Done when

- [x] Agree with Apps how the setting and the matching accent for a built-in picture are stored and read. Describe what happens for a picture chosen outside the collection.
- [ ] Check both directions, an unchanged color, a restart and a refused write. Provide the interface and its fake for setup and Settings.

## Log

- 2026-12-31T12:10Z Proposed to Apps: a setting of its own, apart from the accent, so that equal colors never matter. The system changes the accent with the wallpaper while it is on; choosing an accent by hand turns it off.
  - Built-in pictures carry their accent; a person's own picture takes the nearest one, or none where the picture has no clear color.
  - Begins after T2947, in the same part of the code.
- 2026-12-31T12:51Z assigned: t2949-match-wallpaper
- 2026-12-31T12:51Z Agreed with Apps in all points; T2947 is in, so this starts, on build 87. On at the start in setup, absent stays off, turning it on matches at once, turning it off keeps the color. The five pictures come as WebP, each with a small file beside it that names its color.
- 2026-12-31T12:51Z started
- 2026-12-31T12:53Z Names for Apps (kit/t2949-match-wallpaper):
  - appearance.settings: accentFollowsWallpaper: boolean | undefined, read and written like the other keys. Writing accentColor (any value, also the present one or undefined) writes it false in the same write.
  - wallpaper.settings: choice: "picture" | "gradient" | undefined (new, read only; undefined = nobody has chosen). Writing picture: undefined chooses the gradient by hand.
  - Proposed: matching the gradient leaves the accent as it is (it has no clear color, and nothing changes under a person).
  - The wallpaper and the accent are in two files (the compositor reads one, the portal the other). The helper prepares both, then renames both under one lock, and repairs the pair at its next start if ended between the two.
- 2026-12-31T13:06Z Written on kit/t2949-match-wallpaper (e028662bd0). The new checks failed on the old code and pass on the new (helper part). Reading the color adds 21 ms and under 1 KB to the draw of a picture already tried. Full helper and package checks are running on both processors.
- 2026-12-31T13:06Z checked: Agree with Apps how the setting and the matching accent for a built-in picture are stored and read. Describe what happens for a picture chosen outside the collection.
- 2026-12-31T13:29Z Helper checks pass on both processors but for two clippy complaints found by the first run, fixed in 4dd94a3de8 (arm64: clippy clean, 1062 PASS, no FAIL). The desktop run on e028662bd0 is green; the kit run is started again on 4dd94a3de8.
- 2026-12-31T14:16Z Tried with the real picture helper on arm64: Apps' five lossless WebP pictures are taken and get exactly their side files' colors. Choosing a 6000x4000 picture takes 0.17 s (JPEG), 0.31 s (PNG), 0.49 s (WebP); the helper's peak memory is 8 MB. kit/joint-87 is merged into the branch (a585a2486f) for the repaired checks, and the kit run with x86_64 is started again.
