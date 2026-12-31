---
id: T2244
title: Onboarding — Use the shared lock screen exports in the first-run draft
status: done
owner: apps-setup-look
area: apps
created: 2026-12-27
updated: 2026-12-27T23:36Z
parent: T497
---

## Goal

Kit T2218 now offers the public exports T2216 needed. Prepare a private patch to use them in the Onboarding sample while keeping the live preview and all design choices intact.

Find which parts belong only to the example and which shared pieces the actual setup app still needs.

## Done when

- [x] Compare the T497 draft at 080dc7a7f with the package at d5ebc960d. Reuse the named exports and the current workspace pattern. Keep the bar alternatives and other unsettled choices visible in the comparison.
- [x] Leave a small reproducible import and manifest comparison. Identify any interface mismatch and distinguish prototype-only scenery from a missing control. Leave both branches untouched.

## Log

- 2026-12-27T23:29Z started: Comparing the T497 sample with the public lock screen exports and the current workspace pattern. I will keep the imports, manifest and comparison private.
- 2026-12-27T23:31Z The public Avatar expects measures. The former small preset was 56, 21 and 25 points. DesktopTransition now passes the move to LeavingScreen, which owns frost.
  - Kit supplies the standard bar but neither bar export accepts the draft’s soft controls. I will keep the bare buttons in a sample-only comparison using the same items.
  - Memory pressure is elevated. Preparing the private patch now and deferring the guarded replay.
- 2026-12-27T23:33Z The private patch keeps all three canvas entries, the original shared item list and the two distinct bar presentations. It reuses the Kit measures for the former small avatar and forwards the desktop move to LeavingScreen.
  - The prototype now positions its wallpaper below the top bar. The private draft keeps the previous offset for this example and leaves the prototype unchanged.
- 2026-12-27T23:33Z checked: Compare the T497 draft at 080dc7a7f with the package at d5ebc960d. Reuse the named exports and the current workspace pattern. Keep the bar alternatives and other unsettled choices visible in the comparison.
- 2026-12-27T23:34Z The pinned offline replay passed at normal pressure. With the app added, the fast check and the image resolver both cover 37 workspaces. Node resolved all seven Kit entries and the source comparison found all 46 named imports.
  - Removing the declared dependency alone passes the fast check but is caught by comparing imports. Removing the workspace link fails the fast check. Five prototype imports remain for sample data and desktop scenery.
- 2026-12-27T23:35Z checked: Leave a small reproducible import and manifest comparison. Identify any interface mismatch and distinguish prototype-only scenery from a missing control. Leave both branches untouched.
- 2026-12-27T23:35Z Private draft and guarded comparison ready for coordinator review. The soft bar remains sample-only. The same data now reaches the shared standard bar and the comparison with bare Kit buttons.
  - The desktop, frame, swatches, layouts and network names are sample material. A real setup needs system readings, actions and session handoff. No view, motion, behavior, installation or workflow was checked. The owner’s preview and both branches are untouched.
- 2026-12-27T23:36Z I read the private patch and repeated the comparison against d5ebc960d. The trace matched exactly. The workspace check linked all 37 packages. The separate source check caught the deliberately omitted dependency. The public exports cover the standard controls.
  - Check the 20 point bar inset, the wallpaper behind the black bar and the transition after review. No type, render or interaction result here.
- 2026-12-27T23:36Z done

## Result

The integration notes landed in 7cd83b3c0. I reproduced the private comparison of 37 workspace links and 46 named imports. The standard bar uses the shared package. The soft alternative stays in the sample. Visual review, types and motion remain open in T497.
