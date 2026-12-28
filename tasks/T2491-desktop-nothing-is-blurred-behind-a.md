---
id: T2491
title: Desktop: nothing is blurred behind a banner, a question and the app switcher
status: in-progress
owner: t1118-zoom
area: kit
created: 2026-12-28
updated: 2026-12-28T22:45Z
parent: T203
---

## Goal

On the desktop a banner is a tint and nothing else: about a sixth of what is behind it shows through it sharp, text included.

The design shows the desktop blurred behind it. On the canvas it is, since there the banner and what is behind it are in one window.

On the real desktop the banner has a surface of its own, and the blur has to be asked of the compositor (`isWindowMaterial`, kit/docs/shell-surfaces.md, "The material"). The dock and the launcher ask for it. The banner, the question's card and the app switcher do not.

Found on 2026-12-28 while T1598 was looked at, in a picture of the desktop's own check: the banner had exactly the tint's color over its ground, and the dock beside it the material's.

## Done when

- [ ] A banner, the desktop's question and the app switcher's plate have the desktop blurred behind them, as the dock has, in light and dark
- [ ] The blur comes and goes with the element: no sharp plate, no blur without a plate, and no jump at the start or the end of the fade; with Reduce Motion too
- [ ] Several banners at once each have their own, and one that is swiped or pushed takes its blur along
- [ ] Where the compositor's blur is off, each is opaque and its text readable
- [ ] A check that is red with today's code, on both renderers, and the frame's cost of three banners is measured

## Log

- 2026-12-28T22:43Z started
- 2026-12-28T22:45Z Read first, at kit/joint-67.
  - The app switcher's plate and the desktop's question do not fade, scale or move: they come and go at once. For them it is the same two words the dock has.
  - Only the banner fades, scales, blurs and is pushed on a curve.
  - By reading, today's blur has no strength: a part is told by its place and its corners alone, and the compositor draws it whole. A leaving element is no longer in the tree the parts are read from.
  - Being measured in the real compositor, on both of its renderers, with a fade slowed to 3 s (hosted job gh-52401854893, trial branch kit/t2491-trial).
