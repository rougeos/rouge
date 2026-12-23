---
id: T286
title: Dialogs: large controls, a one-line fixed title, the variable part in the description
status: done
owner: dialogs agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:15Z
---

## Goal

Owner, 2026-12-21: 'Two general guidelines: in dialogs (not small popovers), let's use the large controls.

Also, let's have the title stay on one line (fixed), and let's have the variable part (e.g. file name) be in the description.'

Made the library's default, written in the design notes, and applied to every dialog we have.

## Done when

- [ ] A dialog's controls (buttons, fields, selects, checks and the rest) are the large size by default without each use asking for it; a popover's are unchanged; a check holds both
- [ ] A dialog's title is one line and never wraps;
  - the guideline (a fixed title, the variable part in the description) is in the design notes and the dialog's docs, and every dialog in the library's entries, the canvas and our apps follows it
- [ ] Run read by the coordinator, on main; shown in the owner's canvas

## Log

- 2026-12-21T03:11Z started
- 2026-12-21T03:14Z Read the sizes: Button, IconButton, TextInput (and SearchField), Select, SegmentedControl and JoinedButtons take their size from useControlSize (the toolbar's size inside a Toolbar, regular elsewhere);
  - Checkbox, RadioGroup, Switch, TextArea and Slider default to regular directly. Every one has small, regular and large metrics in scale.ts; the Switch's track alone keeps one size.
  - Plan: one context for the default control size (scale.ts), set by Toolbar (the window's toolbar size), Dialog (large) and Popover (regular, so a popover inside a dialog is not large);
  - every sized control reads it when given no size.
  - Dialogs found: the library's overlays canvas (Rename; Move to Trash), the test app's Rename, the Tasks app's New Task, the canvas example Delete confirmation (TSX and proposed Rust), and two doc examples (localization, developer-experience notes).
  - Branch kit/t286-dialogs.
- 2026-12-21T03:17Z Check written first (behaviour part dialogs, test/dialogs.py and test/app/dialogs.tsx, second shard) and run on the remote machine against main's components (remote run 20261221-031610-2a39):
  - FAIL dialogs.dialog-controls-large (every control 24 pt in the dialog against 28 for large, radios 48 against 56), FAIL dialogs.title-one-line (a long title 72 pt tall, three lines, against 24);
  - the popover, the window, the dialog's own buttons and an explicit small size already as expected.
  - Mechanism committed: ControlSizeContext in scale.ts (DEFAULT_SIZE outside), set by Toolbar to the window's toolbar size, by Dialog to large, by Popover back to regular;
  - Checkbox, RadioGroup, Switch, TextArea and Slider now read it like the others; the dialog's own buttons lose their written size=large;
  - the title is truncate instead of whitespace-normal.
- 2026-12-21T03:20Z After the change, remote run 20261221-031731-d01f:
  - all ten dialogs checks pass (dialog controls 28 pt like their size=large twins, radios 56, slider knob 20; popover, popover inside the dialog and window content 24 like the regular twins; explicit size=small 20; the long title 24 pt, one line, 350 pt wide within the 352 of the panel's content, the accessible name the whole title);
  - typecheck and npm test (all workspaces) pass on the remote machine.
  - Dialogs changed: library canvas Move “Quarterly report” to the Trash? -> Move to Trash? with the name in the description; canvas example Delete “Report”? -> Delete File?
  - (TSX and proposed Rust); localization proposal Delete N tasks? -> Delete Tasks? with the count in the description; developer-experience notes the same as the example.
  - Already fixed titles, now large controls by the default: Rename (library canvas and test app), New Task (Tasks app). New entry Dialog: large controls, a fixed title.
  - Notes in components.md section 13, tokens.md, the components README and dialog.tsx. Workflow run 50720403042 started.
- 2026-12-21T03:39Z Workflow run 50720403042 (cf99980428) passed on arm64: build, unit-pictures, conformance, behaviour-1, behaviour-2 (the ten dialogs checks PASS; painter UNJUDGED as on every branch without the compositor job).
  - Pictures against main's run 50719030714 (same kit tree), byte for byte:
  - 16 changed and 4 new, all meant:
  - Dialog and Dialog: destructive (title moved to the description, Rename's field large), the Tasks app's New Task (field, select and text area large), the code example page Dialog (its code), and the new entry Dialog:
  - large controls, a fixed title (light, dark, scales 1 and 2).
  - The Popover entry and every other picture are unchanged. Final push e08311e7 (comments only) started run 50722632603.
  - Left for the owner: List and Table keep their regular rows in a dialog (content, not controls); the Switch's track keeps its one size (only its label row grows);
  - system dialogs in the specs that name an app (permission, sign-in start) will need the same rule when built.
- 2026-12-21T03:57Z Final run 50722632603 on e08311e7 passed on arm64 (build, unit-pictures, conformance, both behaviour shards, the shard check).
  - Ready for the coordinator's reading; branch kit/t286-dialogs, not merged with main (main has since moved on with T258 stage 3).
- 2026-12-21T03:59Z Merged origin/main into kit/t286-dialogs (20d2d7e9; no rebase): behaviour.sh and the shard table conflicted with canvas-reload;
  - kept every part, dialogs and canvas-reload both in shard 2 (behaviour.sh --list and the table agree). Run 50724756416 started.
- 2026-12-21T04:29Z Run 50724756416 on the merge 20d2d7e9 passed on arm64 (build, unit-pictures, conformance, both behaviour shards, the shard check that every part runs once);
  - the dialogs checks pass in shard 2. x86_64 and macOS not added by the plan (the branch's diff against main has no architecture or Rust change).
- 2026-12-21T04:30Z Landed on main (signed, ec8275fd) from 20d2d7e9; run 50724756416 read by the coordinator: green on arm64.
  - The lists of behaviour parts conflicted again with the day's landings; both sides kept, the partition check passes (25 parts in 2 shards).
- 2026-12-21T04:30Z Coordinator looked at 'Dialog: large controls, a fixed title' rendered from main: the confirmation with a long file name keeps a one-line title with the name in the description; the form's controls in the dialog are larger than the same form's in the popover beside it. The owner's canvas has it by hot reload.
  - Left for the owner's eye: the Switch has one track size and does not grow in a dialog; lists and tables keep regular rows in a dialog.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
Controls in a dialog are large by default, and a popover's stay regular. A dialog's title stays on one line, with the variable part in the description.
On main as ec8275fd, held by the `dialogs` behavior part. The coordinator looked at it in the canvas.
Not asked: the Switch keeps one track size, and lists and tables keep regular rows in a dialog.
