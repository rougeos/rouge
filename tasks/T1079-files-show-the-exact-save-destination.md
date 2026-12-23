---
id: T1079
title: Files — Show the exact Save destination while comparing pictures
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:29Z
parent: T659
---

## Goal

T1075 found that a literal escape and a byte name can look identical before a parent folder has been listed. Show the person where Save will put the document even while Quick Look shows a different picture.

Prepare a design comparison for T659. Keep the existing Attach and Save examples usable and separate the editable name from the full destination. Use sample files only.

## Done when

- [x] Try the current Downloads example and longer paths with repeated folder names. Distinguish an escaped byte from a literal name. Preserve ordinary names and joining characters. Review long and bidirectional examples.
- [x] Keep the filename, destination and buttons legible with and without Quick Look. Check the focused examples offscreen and check types. Keep the current preview available until coordinator review.
- [x] Share pictures and a proposed iteration through T659 for owner review. Leave live file access and verification for the approved design.

## Log

- 2026-12-23T22:13Z started
- 2026-12-23T22:14Z The current T659 entries start in Downloads. The matching offscreen runtime passed its source stamp check against 919d00373. Keeping the registered preview untouched and preparing additional samples in a separate worktree.
- 2026-12-23T22:16Z Scoped types passed. The first offscreen comparison revealed overlap between a wrapped path and the fixed Quick Look panel. A group drawing also left repeated pictures loading after the first. Comparing isolated examples and adjusting the space reserved for the footer.
- 2026-12-23T22:16Z All eight light and dark drawings completed with separate image data per comparison. A 660-pixel Save frame keeps the two-line example clear of the panel. Attach stays at 600. Reviewing legibility with Quick Look closed as well.
- 2026-12-23T22:19Z An unbroken 224-character sample hid the final suffix on the original design branch, which predates Kit T687. Trying a main-based checkout with the existing T866 runtime and Kit wrapping. No changes to the registered branch.
- 2026-12-23T22:20Z Kit T687 on b7b300fd6 wraps the 224-character name and shows FinalProof07.svg intact. The narrower runtime comparison uses generated hills from Kit’s Quick Look example under its decoded-picture API. All nine entries drew in both themes and the scoped types passed.
- 2026-12-23T22:20Z At 980 × 660, the new Kit shows the full 224-character leaf while the selected picture remains visible. At 680 × 360 with the panel closed, it also fits. With Quick Look open its fixed position and height cross into the footer at smaller sizes. Checking pane containment separately.
- 2026-12-23T22:21Z checked: Try the current Downloads example and longer paths with repeated folder names. Distinguish an escaped byte from a literal name. Preserve ordinary names and joining characters. Review long and bidirectional examples.
- 2026-12-23T22:21Z The nine focused entries drew again in both themes. The 980 × 660 Save samples stayed readable with and without Quick Look on Kit with T687. Clipping the panel to fit a smaller pane left almost no picture, so that experiment was discarded. Recommend Kit let the panel fit its available body. No preview registration or thread was changed.
- 2026-12-23T22:21Z checked: Keep the filename, destination and buttons legible with and without Quick Look. Check the focused examples offscreen and check types. Keep the current preview available until coordinator review.
- 2026-12-23T22:21Z blocked: Waiting for Apps review and T659 handoff. The combined design still needs a shared Quick Look sizing solution at smaller heights.
- 2026-12-23T22:21Z unblocked: Comparing the centered panel from the registered design worktree and the existing T650 drawing trial in isolation. Earlier sizing results describe only the committed panel.
- 2026-12-23T22:22Z Correction from the registered preview source. Its local centered T102 panel fits the available body at 980 × 600 and 680 × 360, clearing both Save and the destination. No containment change is needed. The earlier overlap used the fixed panel from the signed base alone.
- 2026-12-23T22:24Z Compared the exact T659 and T650 centered drafts and the existing 52-point drawing variant. Each cleared the destination and buttons at 980 × 600, 800 × 600 and 680 × 360. Restored the 600-point design height. All three scoped type checks and offscreen runs passed.
  - Only the Kit with T687 showed the full unbroken suffix. With the 52-point inset at minimum size the selected row is partly covered and the preview shrinks to about 128 × 80. The registered overlay also drew repeated shared picture bytes. No current preview or Kit files changed.
- 2026-12-23T22:24Z blocked: Waiting for Apps review of the centered comparison and T659 handoff. The long unbroken sample requires Kit T687.
- 2026-12-23T22:24Z unblocked: Checking title discovery and preparing a separate T687-capable design worktree for the Tasks launcher. Keeping the existing T659 registration unchanged.
- 2026-12-23T22:26Z The launcher can discover the centered design and use its matching T866 native module. There is no exact installed package stamp for b7b300fd6, so a first launch will need the standard workspace step. Leaving that step to the launcher. Checking the full Kit and Apps entry roots and removing an extra Browse Home export from the isolated sample.
- 2026-12-23T22:28Z The separate local preview on b7b300fd6 passed scoped types. Both launcher roots supplied 69 entry files with no loading errors. All eight sample titles resolved uniquely through the branch’s focus selector. Light and dark drawings show three distinct generated pictures on the existing 52-point T650 panel. Native module and input hashes matched.
  - No installed package stamp matched this checkout, so standard JS workspace preparation remains for the first launch. No preview registration, owner message, window, build, workflow or install.
- 2026-12-23T22:28Z blocked: Waiting for Apps review and T659 registration by the coordinator. The current preview is unchanged.
- 2026-12-23T22:29Z unblocked: Compared the eight offscreen layouts. Checked the source hashes, native module and entry discovery again, then registered the design examples for T659 iteration 4.
- 2026-12-23T22:29Z checked: Share pictures and a proposed iteration through T659 for owner review. Leave live file access and verification for the approved design.
- 2026-12-23T22:29Z done

## Result

T659 iteration 4 includes all eight sample dialogs. The new destination wraps a long name, distinguishes two lookalike folders and stays visible beneath Quick Look. The Attach and Save controls remain available.

This was a design trial using generated files. The owner’s first launch, input and live handoff remain in T659. No product change landed.
