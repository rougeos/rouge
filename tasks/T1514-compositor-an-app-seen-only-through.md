---
id: T1514
title: Compositor: an app seen only through another window's blur moves once a second
status: done
owner: t1514-seen-through
area: kit
created: 2026-12-24
updated: 2026-12-25T05:52Z
---

## Goal

What is seen through a translucent window moves as smoothly as anything else.

A window that is covered is told to draw once a second only, which spares the battery. The compositor takes a translucent window's blurred background for an opaque cover, so an app wholly behind such a window counts as covered, although its colors show through. A video there would jump once a second.

Found while a script for T1513 was tried: with the app's window wholly behind the translucent one it reached the screen about once a second, and at the full rate that the machine allows when a strip of it stood out.

## Done when

- [x] An app wholly behind a translucent window, and seen through it, is told of each frame like any other: with a check that fails without the change
- [x] An app that really cannot be seen (behind an opaque window) still rests
- [x] The README's sentence on covered windows says which of the two is meant

## Log

- 2026-12-24T22:50Z assigned: t1514-seen-through
- 2026-12-24T22:53Z started
- 2026-12-24T22:53Z Cause read in the code: a drawn material claims its inside opaque, so a surface wholly behind it is Skipped in the pass's render states, loses its primary output and is throttled. Writing the check first, so that it is seen red on a hosted job before the fix.
- 2026-12-24T22:59Z Confirmed on the unchanged compositor (hosted job gh-51681914864, pixman): a window behind a translucent sheet with a material got 2 callbacks in a second and 0 frames presented. That job broke off later on two faults of the check itself (the pointer was where the picture was read; a layer's material object was kept after the layer was destroyed), now corrected. The fix is at fa55254cf; job gh-51682052749 runs it with four faults.
- 2026-12-24T23:18Z Coordinator's four points done in df3742ad5 (doc comment, the pass's own states and no second tracker where nothing is hidden, a check of the shrink way, app_scale's wrapper carries the surface's id). Job gh-51685084601 measures the cost and runs the check with five faults.
- 2026-12-24T23:42Z Head acfd74a13: hosted gh-51686692752 is clean (callback_times, both painters, 42 PASS 0 FAIL) and each of five faults is caught. Cost per pass, gh-51685501387: 0.6 to 2.3 us with 1 or 5 windows with materials, 16 to 22 us with 5 windows all seen through a sheet, about 140 us with 20. Clippy clean. Desktop run 51688007786 started (arm64).
- 2026-12-24T23:59Z Desktop run 51688007786 on acfd74a13 passed, arm64, read job by job: four parts 1436, 1417, 1657, 1598 PASS, 0 FAIL, 0 unjudged, each ending PASS: 0 failed; 357 unit tests; portal and touchpad passed. x86_64 not run. One later commit sets the step's measured time only. Ready for the coordinator.
- 2026-12-24T23:59Z checked: An app wholly behind a translucent window, and seen through it, is told of each frame like any other: with a check that fails without the change
- 2026-12-24T23:59Z checked: An app that really cannot be seen (behind an opaque window) still rests
- 2026-12-24T23:59Z checked: The README's sentence on covered windows says which of the two is meant
- 2026-12-25T01:39Z Nothing more to do on my side: kit/t1514-seen-through at 2af9b3819 waits for the coordinator to take it.
- 2026-12-25T03:19Z blocked: Done and reported; waiting for kit-coordinator to take kit/t1514-seen-through (2af9b3819).
- 2026-12-25T05:52Z done

## Result

On main in 99c6c9d68 and the commits around it: an app that is seen only through another window's blur is told of each frame like any other, and one that nobody can see still rests; kit run 51730465945 and desktop run 51732877608, read job by job.
Seen only as a blur, an app does not keep the screen from turning off, as before (D241).
