---
id: T855
title: Files — Review the existing browser, dialogs and Quick Look designs
status: done
owner: Files design reviewer
area: apps
created: 2026-12-23
updated: 2026-12-23T14:29Z
parent: T117
---

## Goal

Independently inspect rendered Files screens and activity, including the shipped source, active designs and owner comments. Find specific visual and usability defects. Distinguish a generated design limitation from a regression in the working app.

## Done when

- [x] Cover each registered Files design, with real render paths in the private review notes and a public summary on the board. Include both themes and compact sizes where available.
- [x] Rank defects with evidence and name the source task or shared control. Identify what still requires an installed session.

## Log

- 2026-12-23T14:17Z started: Matching Files designs and owner comments to renders and current source.
- 2026-12-23T14:19Z T658 shows Downloads (Incoming) beside a Home listing containing Downloads and Work. Nothing shows that Incoming is inside Work.
  - Both T659 dialogs start in this special case. Try an ordinary account first and show the old and new paths in the separate example.
  - T775 shortens a selected PDF before its extension in Large Icons. Columns can show its full name.
- 2026-12-23T14:22Z High priority. At 680 × 360, six generated viewers clip Cancel and Open Once in T644. Nine push both buttons out of sight. Keep the actions visible as the app list grows.
  - The current browser at minimum size renders two PDF revisions and a document with identical shortened names and the same Kind. Selection still hides the suffix.
  - The empty and unavailable folder states use faint text. An unavailable folder gives no reason or recovery action. Offscreen samples used invented data.
- 2026-12-23T14:25Z The branch and main Kit versions produced identical Open With clipping in both themes. T860–T862 now track the three shared findings.
  - T797 shows four transfers clearly. With six simulated rows at 980 × 600, Keep Both and Skip disappear below the stage. Constrain and scroll the list before connecting a live queue.
  - T634 separates a naming conflict from the edited row by twelve rows in one drawing. Show the warning by the field without moving the list.
- 2026-12-23T14:26Z Reviewed 85 drawings and frames across all 17 registered entries on ten Files tasks. The private index lists each source. Both themes and available compact examples are covered.
  - Main shows the T484 browser. The other designs use generated data. Keep T524’s compact rows, T650’s visible picture during motion and T771’s explicit data choice with Cancel. Lead the two options with the data consequence.
  - After the shared fixes, verify keyboard focus, reordered rows, Quick Look timing, overlays, native file operations and transfer handoff in an installed session. These offscreen drawings cannot verify them.
- 2026-12-23T14:26Z checked: Cover each registered Files design, with real render paths in the private review notes and a public summary on the board. Include both themes and compact sizes where available.
- 2026-12-23T14:26Z checked: Rank defects with evidence and name the source task or shared control. Identify what still requires an installed session.
- 2026-12-23T14:28Z Coordinator matched all ten tasks to the independent review and confirmed examples on current Files and the design branches. T866 tracks the working browser, T856 covers transfers, and Kit took T860–T862. Existing tasks record the remaining design findings. The evidence covers offscreen drawings and source. Installed input remains outstanding.
- 2026-12-23T14:29Z done

## Result

Independent review and follow-ups on main at 795a7497e. The review covered 85 offscreen drawings and frames for 17 entries. T860–T862, T866, T856 and the original design tasks track corrections and installed checks.
