---
id: T1189
title: Files — Trace Open from the picture Quick Look still shows
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:53Z
parent: T650
---

## Goal

The T650 comparison keeps the previous picture on screen while the next one loads. Open names the visible picture. The browser can already have a different row selected. A readable title can differ from the file’s exact name.

Follow the displayed item back to the original row in a trial with generated files. Use a recording launcher. Leave the design review, the installed viewer and the actual opening command in their existing tasks.

## Done when

- [x] Check two quick selection changes, a late picture and thumbnail, a byte name beside a literal escape, the same name replaced and a closed window. Show which item would be handed to the viewer.
- [x] Try an exact handoff to the existing Files open controller. Check that it can reject an unavailable or replaced item without opening the new selection. Record any missing Kit or Files capability and limits. Keep the registered design unchanged.

## Log

- 2026-12-24T02:44Z started
- 2026-12-24T02:46Z On the T650 comparison branch the Open prop accepts the displayed item, and Files looks up that item by its title in the sample. The comparison panel does not wire the callback. Main Kit makes a zero-argument call on the current item.
  - The trial will control the displayed-item callback, use the actual image and open controllers, and record the file path at the launcher boundary.
- 2026-12-24T02:50Z Six generated Linux arm64 cases passed. With A still shown through two steps, ordinary selection Open chose C. The prior picture’s decoder handle had retired. Supplying its captured exact row to the existing single-file controller handed off A, including byte names that differ from the title.
  - Before notification a descriptor check caught a replacement and a missing source. Changing the path after submission still delivered the replacement to the recorder. No viewer ran.
- 2026-12-24T02:52Z checked: Check two quick selection changes, a late picture and thumbnail, a byte name beside a literal escape, the same name replaced and a closed window. Show which item would be handed to the viewer.
- 2026-12-24T02:52Z checked: Try an exact handoff to the existing Files open controller. Check that it can reject an unavailable or replaced item without opening the new selection. Record any missing Kit or Files capability and limits. Keep the registered design unchanged.
- 2026-12-24T02:52Z The public QuickLookItem.open callback supplied the facts for the shown file. The seventh generated case retired a pending action when the next picture arrived and rejected an earlier callback even after returning to the original row. Seven passed on the Linux guest. Viewer activation and thumbnail-only display are outside this probe.
- 2026-12-24T02:52Z The seven records matched on repeat. Keep the exact row and folder with the displayed ID, independent of the current selection. A thumbnail can replace the item object under the same ID.
  - Kit needs to send the displayed ID on Open and expose when a display retires. A read before submission can lose foreground activation. Kit documents that Open sends the path and another file can take it. No design changes or permission changes.
- 2026-12-24T02:52Z blocked: Awaiting Apps coordinator replay and review of the seven generated cases.
- 2026-12-24T02:53Z unblocked
- 2026-12-24T02:53Z Coordinator replay with the Linux arm64 JPEG helper passed all seven cases in 1.64 seconds and reproduced every recording. The recorder saw the ordinary image for the raw byte key and the slow image for the literal escape.
  - Sent the handoff requirements to Kit for T102 if Open remains in the design. A title cannot identify the underlying file.
- 2026-12-24T02:53Z done

## Result

Replayed seven cases with real image reads and a recording launcher. The selected row and displayed picture can differ. Retaining the displayed ID and original row delivered the intended byte path and let Files drop a stale action.

The comparison panel has only Close. This trial supplied the callback. An app can still receive a replacement after the path leaves Files. The design, focus on launch and a real viewer remain unverified.
