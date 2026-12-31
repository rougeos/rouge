---
id: T2198
title: Files — Keep the chosen folder through Attach and Save in the sample
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:24Z
parent: T659
---

## Goal

The Mail sample in T659 can lose the folder when two pictures have the same name. It can offer to save in Home while another folder is highlighted. T2197 traced both differences from the Files request controller.

In a private copy, carry each address through the sample. Show how confirming a highlighted folder opens it with the draft name intact. Keep the full and compact layouts requested in T659 and leave the current preview unchanged.

## Done when

- [x] Show the same picture name in two different folders and the two distinct returns to Mail. Keep the original path keys through both ways to attach a picture.
- [x] Compare a highlighted folder, the opened folder and a subsequent Replace prompt. Keep the typed name and identify the destination consistently. Leave a scoped patch and repeatable drawings for review before interaction or installed checks.

## Log

- 2026-12-27T21:20Z started
- 2026-12-27T21:20Z Comparing the two ways to attach a picture and the selected folder in Save with the Files request controller. The draft and drawings will stay separate from iteration 6.
- 2026-12-27T21:21Z The row action and Attach button each passed the leaf alone. Both now use the same raw child path as Save in a private copy. The Mail return reuses its existing destination display.
  - A folder selection now offers Open Folder. Visiting it keeps the draft and recomputes a possible replacement there. Focusing the name clears a navigation selection, as in the request controller.
- 2026-12-27T21:22Z Reviewed generated drawings at 680 × 360 and 980 × 600. The original Mail returns both show 01 Dawn.svg. The draft shows Home / Documents / 01 Dawn.svg and Home / Downloads / 01 Dawn.svg. Both Attach routes build the target from the current path and the row key. No input was sent.
- 2026-12-27T21:22Z checked: Show the same picture name in two different folders and the two distinct returns to Mail. Keep the original path keys through both ways to attach a picture.
- 2026-12-27T21:23Z The four-file sample patch applies cleanly to the private copy of 124beb3b9 and passed the scoped Files type check. All 80 offscreen drawings completed. Open Folder fits beside the draft at both widths. The next views show Documents, the same filename and Replace naming Documents. The compact form keeps Where.
  - The drawings use independent preset states. Input ordering and installed behavior remain unchecked. The current preview is unchanged. Ready for coordinator review.
- 2026-12-27T21:23Z checked: Compare a highlighted folder, the opened folder and a subsequent Replace prompt. Keep the typed name and identify the destination consistently. Leave a scoped patch and repeatable drawings for review before interaction or installed checks.
- 2026-12-27T21:24Z I checked the two Mail returns at 680 points. Both show the folder and filename. The original showed only the filename. The subsequent drawings show Open Folder, then Save with the name intact and Replace naming Documents.
  - Both callbacks join the original key to the selected path. Check focus and event ordering after design approval.
- 2026-12-27T21:24Z done

## Result

The private sample now carries the folder through both Attach routes. In the proposed Save sequence a highlighted folder opens first and the draft survives. Reviewed the source and the English drawings. Interaction and installation await the design round.
