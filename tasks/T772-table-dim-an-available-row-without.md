---
id: T772
title: Table — Dim an available row without disabling it
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-31T06:51Z
blocked: the owner's word on iteration 2 (two looks, with the share of an installation)
waiting: the owner
parent: T771
preview: canvas kit/t772-today: Table: rows whose item is not there now
---

## Goal

In the Files Apps location, a removed app with saved data stays below installed apps. The owner proposed dimming these rows. The row must still support selecting the app and double-clicking to see reinstall options.

A two-row Table illustrates this. The installed row has a name and image. The removed row has its saved name, image and an explicit Uninstalled label. iconTone affects icons, and isDisabled prevents activation. Files needs a secondary appearance for an interactive row, including its text and image.

## Choice

Rows of a removed app are paler but still work, and app icons have no line around them: is this look right?

1. Ship it
2. Not yet: I say what to change

Lean: 1

## Answer

- 2026-12-27T03:05Z option 2: Not yet: I say what to change

## Thread

- 2026-12-27T03:05Z owner: I don't love having 3 states here. Could we get around it by letting the user select installing apps? They won't be able to run those, but could move to trash and that would cancel the install.
- 2026-12-27T03:05Z agent, state: seen
- 2026-12-27T03:06Z agent, state: two states instead of three, a few minutes
- 2026-12-27T03:06Z agent, iteration 1: two states instead of three: an app that is there, and one that is not there now
  - an app being installed now looks as a removed one does, paler, since neither can be opened; the Status column says which it is
  - it can be selected and reached with the keyboard. That Move to Trash cancels the install is for Files to do: I pass your words on to the coordinator
  - the icons have no line around them, as before
  - your turn: is this right, or what should change?
- 2026-12-27T03:10Z agent, iteration 2: An app being installed now says how far it is.
  - Videos and Player show their share in the Status column. The switch above the tables lets both go on, and each app takes its full contrast when it is done.
  - What to look at: whether the changing number is easy to read on the paler row and on a selected one.
  - The two looks are as they were. What I still wait for is whether two looks instead of three is right.
- 2026-12-28T10:13Z owner: We need to keep the lighter rows lighter even when focused.
- 2026-12-28T10:13Z agent, state: Seen: a selected row that is not there keeps its paler text. Some minutes.
- 2026-12-28T10:15Z agent, iteration 3: The paler rows stay paler when they are selected.
  - With the focus, on the yellow, their words are the dark ink at 70%, and the app's icon stays faded. Without the focus, on the gray, they are as at rest.
  - An app that is there keeps its full contrast, so the two can be told apart in a selection too.
  - What to look at: whether "Installing, 42%" is still easy to read on the yellow in dark. It is the faintest of them, 3.6 to 1; at 80% it would be 4.4 to 1, and less paler.
  - Is this right to go in?
- 2026-12-31T02:00Z agent: The preview is on today's version and opens quickly again.
  - A correction: I asked whether this is right to go in. It went in with the 63rd build, before you answered, so it is in the system today. I change it if you want it otherwise.
  - The app icons also have the tile and the shadow they have everywhere else now, which came after the round.
- 2026-12-31T06:51Z agent: A clearer question, since the last one was muddled. In the list of apps in Files, an app that you cannot open now, because it was removed or is still being installed, has a paler row. You can still select it. This look is in the system already: it went in before you had answered, which was our mistake, and any of it can still change.
  - You asked that these rows stay paler when they are selected, and they do
  - One thing to look at in Open Preview: in dark, select an app that is being installed. "Installing, 42%" is then dark text on yellow, and it is the hardest of them to read
  - Keep: it stays as pale as it is now (my pick, since it is what you asked for)
  - Stronger: easier to read, but the row stands out less as one you cannot open
  - Your turn: keep, or stronger?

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
- 2026-12-27T03:05Z answered: option 2 (Not yet: I say what to change)
- 2026-12-27T03:06Z The owner answered (2026-12-27T03:05Z): "I don't love having 3 states here. Could we get around it by letting the user select installing apps? They won't be able to run those, but could move to trash and that would cancel the install."
  - Iteration 2 (this branch, no change to the table itself): an app being installed is a row whose item is not there now, as a removed one is. No row of the apps' list is disabled any more. Looked at in light and dark.
  - The table keeps its disabled rows for other lists, such as a file chooser's.
  - What Files does with it, no opening and Move to Trash as a cancel, goes to the coordinators.
  - After a yes: the picture check that reads the three steps in this entry is written again for two.
- 2026-12-27T03:06Z blocked: the owner's word on iteration 2
- 2026-12-27T03:06Z blocked: the owner's word on iteration 1 (two states)
- 2026-12-27T03:06Z The tool numbers it iteration 1: the round before was a question without one. It is 625489343 on kit/t772-absent-main.
- 2026-12-27T03:10Z dfe1910c0 on kit/t772-absent-main: the entry shows an installation's share as words in the Status column, and a switch lets it go on. The table is unchanged.
  - Contrast measured in the Mac picture: on a paler row 5.3 to 1 in light and 6.8 in dark; on a selected row 9.1 and 5.9 with the focus, 14.4 and 9.6 without it.
  - A table's cell holds text only, so a progress bar in a row is not possible today. The bar we have is in the accent, which is also the color of a selected row with the focus.
  - Checked: types, 191 plain tests, the entry drawn and looked at in light and dark, and once more at a later step (Videos done, Player at 82%). The switch itself is not tried live.
  - Seen on the Mac at scale 2: the header reads 0.34 pt off its center in dark. To be read on Linux in the run after the owner's word.
- 2026-12-27T03:10Z blocked: the owner's word on iteration 2 (two looks, with the share of an installation)
- 2026-12-27T03:11Z Apps replayed the cancel with simulated replies (T1933): the two looks are enough for it, and the table needs nothing more.
  - An app being installed stays selectable all the time. Move to Trash can cancel it while it waits, is prepared or downloads; once the files are being put in place, it can no longer be canceled.
  - The entry's note says an app being installed can be moved to the Trash, without that limit. The sentence is corrected with the work after the owner's word, and Files' own behavior stays with Apps.
- 2026-12-28T10:15Z The owner's word, 2026-12-28T10:13Z: "We need to keep the lighter rows lighter even when focused."
  - Done in c77bf794c on kit/t772-absent-main: a row whose item is not there keeps its paler text, icon and picture when it is selected, with the focus and without it.
  - Types and 191 plain tests pass, one of them rewritten for this. Looked at the entry in light and dark. Shown as iteration 3.
- 2026-12-28T14:08Z t2060-lists: on kit/t2060-lists as the owner settled it on 2026-12-28T10:13Z (paler rows stay paler when selected), brought over the rows that open (T1661). The picture check of this look is written for two looks and a paler selection. Hosted run to come. The question stays open.
- 2026-12-28T14:41Z t2060-lists: gh-52311841795: 3 faults seen red; the no-line check looked at the old place of the icon and is repaired. Rerun gh-52317673950.
- 2026-12-28T15:26Z gh-52323554828: table-drawn-back checks pass at both scales, the dim fault (no fade on a drawn icon) turns all four red.
- 2026-12-28T15:35Z The entry of rows that stand back looked at again with its ordinary icon (gh-52325815935 pictures).
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-31T01:59Z The round needs no porting: today's main has the look and the entry 'Table: rows whose item is not there now' (kit/t772-today is main at d305c368b4). App icons are now drawn by the one icon control (T2330), not as posted. Types and the structure test pass; looked at off screen, light and dark; the switch works. Not posted.
- 2026-12-31T02:00Z preview: canvas kit/t772-today: Table: rows whose item is not there now
