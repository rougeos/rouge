---
id: T772
title: Table — Dim an available row without disabling it
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-26T15:28Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T771
preview: canvas kit/t772-absent-main: Table: rows whose item is not there now
---

## Goal

In the Files Apps location, a removed app with saved data stays below installed apps. The owner proposed dimming these rows. The row must still support selecting the app and double-clicking to see reinstall options.

A two-row Table illustrates this. The installed row has a name and image. The removed row has its saved name, image and an explicit Uninstalled label. iconTone affects icons, and isDisabled prevents activation. Files needs a secondary appearance for an interactive row, including its text and image.

## Choice

Rows of a removed app are paler but still work, and app icons have no line around them: is this look right?

1. Ship it
2. Not yet: I say what to change

Lean: 1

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
- 2026-12-26T11:54Z started
- 2026-12-26T11:54Z T642 is on main (da943d46f), so this goes on. The table there has changed much since the candidate, so it is brought over by hand to kit/t772-absent-main, and then gets its checks.
  - The owner has seen dimmed rows in the Files round (T771, from iteration 2 on) and has not objected to them; no word of theirs settles them yet.
- 2026-12-26T11:58Z preview: canvas kit/t772-absent-main: Table: rows whose item is not there now
- 2026-12-26T11:58Z On today's main: 51a78de0e on kit/t772-absent-main, no Rust in it. The table takes isAbsent, which rows' items are not there now.
  - At rest such a row's text and icon are secondary and its picture at half strength; selected, it looks as any selected row. A disabled row is paler still, and its picture is at half strength too now.
  - Checked: types, 191 plain tests, the entry drawn off screen and looked at in light and dark. Twelve new picture checks pass, and the six that measure the look fail with it taken out.
  - The file chooser of the opening check has its folder link absent now, so pressing, opening, the arrows, Select All and a screen reader's requests are all tried on such a row. That runs on Linux in job gh-51944390720.
- 2026-12-26T12:06Z The coordinator's word: a column whose pictures are apps' icons says so (isPictureIcon), and they have neither the corner nor the thin line of a photo. It is in this branch, in the same entry as the paler rows.
  - The pictures are with the coordinator; then the owner is asked whether the look is right.
- 2026-12-26T12:10Z The coordinator agreed to the pictures, with our own icons in the place of made-up ones: d7d0905b1 draws Mail, Notes, Videos, Browser and Music in the entry.
  - A column says isPictureIcon when its pictures are icons: they are drawn without a photo's corner and line (1855c49dd).
  - Looked at in light and dark, enlarged: none of the five drowns on the yellow selection. Mail comes nearest (its top edge is close to the yellow; the envelope and the lower edge stand out). On a white row the white ground of Notes and Music is barely seen, and their symbols are clear.
  - Checked: types, 18 plain tests of the table and the structure, the entry's 16 picture checks.
- 2026-12-26T12:10Z asked: Rows of a removed app are paler but still work, and app icons have no line around them: is this look right? (1: Ship it; 2: Not yet: I say what to change)
- 2026-12-26T12:23Z Hosted job gh-51944390720 on 51a78de0e (arm64) is read: 762 behaviour checks and 1215 picture checks pass, and none of the table's fails.
  - Its one failure is a time limit: the prototypes' part was stopped at its 300 seconds on this runner, so the prototypes' last checks did not run there. Five of its checks of motion were not judged, for too few frames.
  - A second job runs on d7d0905b1, which has the icons without a line. The prototypes' part is left to the full run.
- 2026-12-26T12:42Z Hosted job gh-51947172775 on d7d0905b1 passed (arm64): 492 behaviour checks and 1223 picture checks, none failed, none not judged. 32 of the pictures' are this look's, at scale 1 and 2.
  - Its light and dark pictures at scale 1 are looked at: as on the Mac.
  - Main merges without a conflict. What is left is the owner's word, then the full run, which also covers the prototypes' part.
- 2026-12-26T15:28Z T1671 is on main now. Main is merged here after the owner's word, so that the open preview stays as it is.
  - Tried without touching the branch: three conflicts, in the design page, the changes page and the picture check that both tasks extended.
