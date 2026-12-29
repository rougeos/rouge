---
id: T2419
title: Files — Explain a refused name in New Folder and Save As
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T18:05Z
parent: T659
---

## Goal

Use the shared field error approved in T1900 for the name in New Folder (T634) and in both forms of Save As (T659).

A field explains why a name cannot be used. A folder that cannot be opened or a disk that did not answer needs a separate message that remains visible when focus moves.

Keep the existing rules for valid names, overwriting files and access. Leave the access review in T659 iteration 8 untouched and keep production dialogs off.

## Done when

- [x] New Folder and both Save layouts show one explanation at the name field without moving other controls. Submitting an invalid name focuses the field. Editing clears the explanation.
- [x] Check Return and pointer submission, folder navigation, conflicts and replacement. Invalid input never creates a folder or hands over a destination. A disk or service failure still has its own notice.
- [x] Review the running dialogs and the accessibility tree. Check both Linux architectures with Kit and keep the access design and production switch separate.

## Log

- 2026-12-28T15:23Z started
- 2026-12-28T15:23Z The shared field is on main. Checking name validation separately from request failures in the approved dialogs. Use kit/t2419-files-fields for this change.
- 2026-12-28T15:25Z Save As currently uses the same line for a rejected name and a request failure, adding 22 pt to Simple Save for either. New Folder disables Create before submission.
  - Only name failures keep the New Folder editor open after a write. Disk and permission failures already use a separate dialog.
- 2026-12-28T15:28Z New Folder and both Save layouts now use TextInput.error and request focus on a refused submission. Save As reuses the localized spelling checks and keeps its separate replacement rule.
  - The Files type check passed. Refreshing the German and Korean catalogs removed one generic message and kept all 115 other translations.
- 2026-12-28T15:30Z Checked all 11 Files canvas entries in light and dark appearances. The type, structure and translation checks and the app build passed.
  - In a separate offscreen run, pressed New Folder and Create with an empty name, then Save with a slash in both layouts. All three fields had focus, were marked invalid and had the reason in their accessibility description. The button and field bounds stayed identical. A simulated disk timeout used a separate alert.
- 2026-12-28T15:31Z The focused New Folder and chooser tests pass. They cover Return and Create or Save, focus requests, blank and long names, a late collision, Open Folder, replacement and disk failures.
  - Simple Save stays at 440 × 175 pt for a rejected name. A disk failure keeps its own notice after focus moves.
- 2026-12-28T15:32Z checked: New Folder and both Save layouts show one explanation at the name field without moving other controls. Submitting an invalid name focuses the field. Editing clears the explanation.
- 2026-12-28T15:32Z A further test sent Return with the keystroke that first made a name longer than 255 bytes. Save correctly withheld the destination but missed the explanation. Fixing that sequence before the Linux checks.
  - In the 980 × 600 browser the shared error appears above the field when there is no space below.
- 2026-12-28T15:32Z Kit accepted this Files-only change for the 64th combined run on both Linux architectures. Send the signed revision and its base by 17:30 UTC. Do not start a duplicate workflow.
- 2026-12-28T15:33Z A test with the last byte and Return in one turn caught a missed explanation. Save now explains the submitted text and still requires the draft the request observed before handing anything over.
  - A refusal keeps only the name and its explanation. Changing the folder or its listing clears it, including on Back. Type checking and the updated chooser test passed.
- 2026-12-28T15:34Z The final local Files suite passed 730 tests in 29 s with 100 skipped on macOS and no failures. The chooser check also confirms the alert remains present after blur and a cached return to the same folder does not revive an old conflict.
  - The Files changes are ready for coordinator review and the combined Linux checks.
- 2026-12-28T15:34Z checked: Check Return and pointer submission, folder navigation, conflicts and replacement. Invalid input never creates a folder or hands over a destination. A disk or service failure still has its own notice.
- 2026-12-28T15:34Z Reviewed and signed 62c86af76 on 967a97f37. Sent it to Kit for build 64. The final local suite, Files types, six structure checks, catalogs and bundle passed. Verified all 11 entries and checked focus, descriptions and unchanged button bounds in three offscreen dialogs again.
  - The change touches only Files. The production listener stays off. The separate access preview is still on 474a3ccb8.
- 2026-12-28T15:34Z blocked: Waiting for Kit build 64 to check 62c86af76 on arm64 and x86_64 and land it on main. Check the Files results and merged code before closing.
- 2026-12-28T16:11Z The name fields are also in the Files trial a60b9c4be. Linux arm64 52333161340 and x86_64 52333146511 each passed 831 unit tests with one Mac-only skip and all 108 desktop checks. The combined Kit 64 build is still ahead.
- 2026-12-28T17:17Z On main with the 64th build (642944739). Left: the review of the running dialogs, with the apps' coordinator.
- 2026-12-28T18:03Z unblocked: Kit 64 landed at 642944739. The Files tree matches 66c56df9c, and the four name-field source files match 62c86af76. Main runs 52345559535 and 52345565233 passed on arm64 and x86_64. Rechecking the dialogs from main offscreen.
- 2026-12-28T18:05Z Ran the dialogs offscreen from a fresh install of main 2c62e1055 with the Kit 64 native module. Checked the pictures and accessibility trees in light and dark with an empty folder name and a slash in both Save layouts.
  - The name field had focus, an invalid state and the reason in its description. Fields and buttons stayed in place. In Simple Save the tooltip overlapped part of Where until focus moved there. The description remained available after focus moved.
  - A simulated disk timeout had its own alert. No name field was marked invalid for that failure. Access iteration 8 and the production switch are unchanged.
- 2026-12-28T18:05Z checked: Review the running dialogs and the accessibility tree. Check both Linux architectures with Kit and keep the access design and production switch separate.
- 2026-12-28T18:05Z done

## Result

New Folder and both Save As layouts explain a refused name at the field. A disk failure has its own alert.

The change landed with Kit 64 at 642944739. Both Linux architectures passed. The offscreen review from main covered focus, the accessibility descriptions and the positions of the controls.

Production dialogs remain off. T659 tracks the access review separately.
