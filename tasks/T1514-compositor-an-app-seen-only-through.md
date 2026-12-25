---
id: T1514
title: Compositor: an app seen only through another window's blur moves once a second
status: in-progress
owner: t1514-seen-through
area: kit
created: 2026-12-24
updated: 2026-12-24T22:59Z
---

## Goal

What is seen through a translucent window moves as smoothly as anything else.

A window that is covered is told to draw once a second only, which spares the battery. The compositor takes a translucent window's blurred background for an opaque cover, so an app wholly behind such a window counts as covered, although its colors show through. A video there would jump once a second.

Found while a script for T1513 was tried: with the app's window wholly behind the translucent one it reached the screen about once a second, and at the full rate that the machine allows when a strip of it stood out.

## Done when

- [ ] An app wholly behind a translucent window, and seen through it, is told of each frame like any other: with a check that fails without the change
- [ ] An app that really cannot be seen (behind an opaque window) still rests
- [ ] The README's sentence on covered windows says which of the two is meant

## Log

- 2026-12-24T22:50Z assigned: t1514-seen-through
- 2026-12-24T22:53Z started
- 2026-12-24T22:53Z Cause read in the code: a drawn material claims its inside opaque, so a surface wholly behind it is Skipped in the pass's render states, loses its primary output and is throttled. Writing the check first, so that it is seen red on a hosted job before the fix.
- 2026-12-24T22:59Z Confirmed on the unchanged compositor (hosted job gh-51681914864, pixman): a window behind a translucent sheet with a material got 2 callbacks in a second and 0 frames presented. That job broke off later on two faults of the check itself (the pointer was where the picture was read; a layer's material object was kept after the layer was destroyed), now corrected. The fix is at fa55254cf; job gh-51682052749 runs it with four faults.
