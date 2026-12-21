---
id: T286
title: Dialogs: large controls, a one-line fixed title, the variable part in the description
status: in-progress
owner: dialogs agent
area: kit
created: 2026-12-21
updated: 2026-12-21T03:14Z
---

## Goal

Owner, 2026-12-21: 'Two general guidelines: in dialogs (not small popovers), let's use the large controls. Also, let's have the title stay on one line (fixed), and let's have the variable part (e.g. file name) be in the description.' Made the library's default, written in the design notes, and applied to every dialog we have.

## Done when

- [ ] A dialog's controls (buttons, fields, selects, checks and the rest) are the large size by default without each use asking for it; a popover's are unchanged; a check holds both
- [ ] A dialog's title is one line and never wraps; the guideline (a fixed title, the variable part in the description) is in the design notes and the dialog's docs, and every dialog in the library's entries, the canvas and our apps follows it
- [ ] Run read by the coordinator, on main; shown in the owner's canvas

## Log

- 2026-12-21T03:11Z started
- 2026-12-21T03:14Z Read the sizes: Button, IconButton, TextInput (and SearchField), Select, SegmentedControl and JoinedButtons take their size from useControlSize (the toolbar's size inside a Toolbar, regular elsewhere); Checkbox, RadioGroup, Switch, TextArea and Slider default to regular directly. Every one has small, regular and large metrics in scale.ts; the Switch's track alone keeps one size. Plan: one context for the default control size (scale.ts), set by Toolbar (the window's toolbar size), Dialog (large) and Popover (regular, so a popover inside a dialog is not large); every sized control reads it when given no size. Dialogs found: the library's overlays canvas (Rename; Move to Trash), the test app's Rename, the Tasks app's New Task, the canvas example Delete confirmation (TSX and proposed Rust), and two doc examples (localization, developer-experience notes). Branch kit/t286-dialogs.
