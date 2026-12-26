---
id: T772
title: Table — Dim an available row without disabling it
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
blocked: waits behind T642, whose look is with the owner; the candidate is drawn (704b81a10), its checks come after
parent: T771
preview: canvas kit/t772-absent-rows: Table: rows whose item is not there now
---

## Goal

In the Files Apps location, a removed app with saved data stays below installed apps. The owner proposed dimming these rows. The row must still support selecting the app and double-clicking to see reinstall options.

A two-row Table illustrates this. The installed row has a name and image. The removed row has its saved name, image and an explicit Uninstalled label. iconTone affects icons, and isDisabled prevents activation. Files needs a secondary appearance for an interactive row, including its text and image.

## Done when

- [ ] Give Files a way to draw the second row with less emphasis. Keep the explicit status, selection contrast in both appearances, focus, keyboard and pointer activation and accessibility intact.
- [ ] Distinguish enabled rows with secondary styling from disabled rows. Share a candidate with Apps for the T771 design round and coordinate verification with Kit.

## Log

- 2026-12-23T11:57Z assigned: t642-table-pictures
- 2026-12-23T11:57Z Given to the agent that built the table's pictures. The first idea to try: a row property with a meaning (the item is not there now), not an opacity, so that selection and focus keep their full contrast and the row still answers to the pointer and the keyboard.
- 2026-12-23T12:09Z started
- 2026-12-23T12:11Z preview: canvas kit/t772-absent-rows: Table: rows whose item is not there now
- 2026-12-23T12:11Z A candidate is pushed: 2aef81344 on kit/t772-absent-rows, from main, no Rust in it.
  - The table takes isAbsent, a function that says which rows' items are not there now.
  - At rest such a row has secondary text and its icon or picture at half strength. Selected, it looks as any other row. It is selected, opened and reached with the keyboard as before: nothing but the drawing changed.
  - A disabled row stays apart: its text is paler (tertiary), and it cannot be selected. A row that is both is drawn disabled.
  - Checked: types clean; the entry drawn off screen and looked at in light and dark: at rest, selected with the focus, selected without it. Not tried in a live window, and it has no check of its own yet.
  - Seen, and not changed: a disabled row's icon or picture is not faded, in any table today.
- 2026-12-23T12:16Z 704b81a10: a disabled row's icon or picture fades with its text too, on the kit coordinator's word: an icon that looks usable beside text that does not is a fault. This changes disabled rows in every table. Looked at in light and dark.
- 2026-12-23T16:54Z blocked: waits behind T642, whose look is with the owner; the candidate is drawn (704b81a10), its checks come after
