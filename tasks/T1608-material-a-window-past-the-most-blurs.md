---
id: T1608
title: Material: a window past the most blurs shows the desktop through it
status: in-progress
owner: t614-notch-title
area: kit
created: 2026-12-26
updated: 2026-12-29T00:19Z
parent: T828
---

## Goal

At most 32 materials are blurred in one picture. A window of ours past that shows the desktop sharp through its see-through color, on both renderers. Seen in T828's trial.

The bar over other makers' apps has the cure already: an opaque color in a picture without its blur. A window's own color has none to fall back on, because the app tells only one.

Either the app tells a second, opaque color, or the compositor makes one. The colors are being picked again in T1604, so this waits for them.

## Done when

- [ ] It is decided where the opaque color comes from, after T1604
- [ ] A window past the cap is drawn opaque, in the tone of a window without a blur, on both renderers
- [ ] A check with more windows than the cap, seen to fail without the repair

## Log

- 2026-12-26T16:27Z Worked out on T1604's four pairs: no one fixed opaque tone fits them all. What is seen through a blurred window is mostly the wallpaper, so a gray that is right over a light wallpaper is wrong over a dark one.
  - Proposal: the compositor makes the color, from the average of the wallpaper behind the window, with the material's own fill and saturation put over it as the blur does. An app then has nothing more to tell.
  - Over a middle gray the four pairs give, light and dark: 1 #e5e5e5 and #373737; 2 #dbdbdb and #202020; 3 #e0e0e0 and #2b2b2b; 4 #eeeeee and #2a2a2a.
  - It is built once the owner has picked the pair in T1604.
- 2026-12-29T00:19Z assigned: t614-notch-title
- 2026-12-29T00:19Z Decided by the coordinator: the compositor makes the opaque color from the wallpaper behind the window, as proposed on 2026-12-26. For the desktop's 69th build.
- 2026-12-29T00:19Z started
