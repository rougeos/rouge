---
id: T854
title: Apps — Review the existing app designs and working screens
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T14:42Z
parent: T118
---

## Goal

The owner, 2026-12-23

“Review also all the existing work you've done, not just future work.”

Review the existing Apps work, including early designs still on branches, against the goals in their threads. Start from the screens people actually see. Check hierarchy, content quality, grouping, iconography, readable type and contrast, alignment, space, window resizing, navigation, keyboard use and what happens with real amounts of data. Check the distinction between generated examples, working code and installed behavior.

## Done when

- [x] Account for each original Apps design and its current entry, including Files and Quick Look, Preview, Store, Settings, Task Manager, Notes and Onboarding. Identify any checks that lack a usable render or live environment.
- [x] Get an independent reading of existing screens, inspect the results and record concrete findings, affected views, severity and next steps. Tie changes to the original task and keep approved behavior.
- [x] Correct confirmed issues that can be fixed in the design round. Review revised renders and send shared issues to Kit. Record outstanding work and evidence.

## Log

- 2026-12-23T14:17Z started: Matching task previews to rendered screens and checking the current branches and main. The first Store and Task Manager readings are in T508 and T506. T855 is an independent Files review.
- 2026-12-23T14:17Z The existing Store sample dedicates 248 points to a three-item navigation list even at 640 points wide. Two independent readings found little room to discover other apps. The Task Manager sample separated two short notes by 342 pixels. Reviewed the centered replacement in both window sizes and posted T506 iteration 2.
- 2026-12-23T14:24Z Confirmed the clipped Open With actions, identical shortened filenames and faint folder states in offscreen drawings. Sent T860, T861 and T862 to Kit. The Onboarding reply on T497 also confirms the sample starts too far into setup to explain the product.
- 2026-12-23T14:25Z Reviewed six Onboarding screens, nine Storage states, Notes at full and minimum size and T849’s picture, PDF and damaged file. T864 asks about the first sign-in. T496 needs a writing surface that fills the window. T802 needs a clear account denominator. T862 includes Preview’s page and zoom text.
- 2026-12-23T14:27Z Independent review of T508’s first Discover drafts in both themes. Distinct app icons and short purpose lines make the picks easy to compare. The three collection images have no visible labels at 1024 × 724. Increase contrast for See All in light.
  - At 640 × 360 only two complete picks fit. All eight categories sit behind a sidebar icon. Try a Browse label, less vertical space and room for a longer featured title. Check keyboard search and restoring the list after viewing an app separately.
- 2026-12-23T14:28Z checked: Account for each original Apps design and its current entry, including Files and Quick Look, Preview, Store, Settings, Task Manager, Notes and Onboarding. Identify any checks that lack a usable render or live environment.
- 2026-12-23T14:29Z Corrected the T802 reading after comparing the earlier pass with the registered source and drawings. The account and disk are already labeled separately. Kit accepted the T860–T862 cases. T865 covers first-frame size and resize for Preview.
- 2026-12-23T14:30Z Third Store draft reviewed. Collection names fit, See All has stronger contrast and Browse is labeled in the compact window. The compact Star Atlas page keeps its name, publisher, Install and size clear. Permission requests appear below the fold there. Consider explicit sorting in All Apps and retaining the publisher alongside installed status in large results.
- 2026-12-23T14:33Z The dated review covers all 16 original design tasks at 7f7917597, with separate notes on controller and provider work. The second Store review accepted Discover, the compact Browse label, labeled collections and the product hierarchy. The final draft sorts All Apps alphabetically. The offscreen audio results before and after visiting Orchid Radio were byte-identical.
- 2026-12-23T14:33Z checked: Get an independent reading of existing screens, inspect the results and record concrete findings, affected views, severity and next steps. Tie changes to the original task and keep approved behavior.
- 2026-12-23T14:35Z The review is on main at b248e4495. T508 iteration 2 and T506 iteration 2 are in the original design threads. T497 now has a full staged setup flow. T856 is correcting transfer overflow. Rechecked the final Store sample in both themes, including Back restoring the exact rows after a detail page.
- 2026-12-23T14:39Z Posted T497 iteration 2 with full first-run and personal setup designs. T870 covers a clipped long recovery confirmation. T496 is revising the editor. T856 is revising the conflict controls at six simultaneous copies.
- 2026-12-23T14:41Z Rechecked T856 at 680 × 360 with two conflicts. Both actions remain visible. The ordinary proposed filename now loses its suffix there. Requested the complete sample name and access to long names. Kit T858 covers the missing disabled state. T791 tracks editable title and body constraints in Notes.
- 2026-12-23T14:42Z checked: Correct confirmed issues that can be fixed in the design round. Review revised renders and send shared issues to Kit. Record outstanding work and evidence.
- 2026-12-23T14:42Z done

## Result

Reviewed all 16 existing design tasks. The report is on main at b248e4495 in specs/apps-review-2026-12-23.md.
Store, Task Manager and Onboarding have second iterations in their original threads. The transfer and Notes changes continue on T856 and T496. Kit has the shared issues in T791, T858, T860–T862, T865 and T870.
Offscreen review leaves keyboard, real window behavior, service integration and clean installs open in the delivery tasks.
