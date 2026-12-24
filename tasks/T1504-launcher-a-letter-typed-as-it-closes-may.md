---
id: T1504
title: Launcher: a letter typed as it closes may be there at the next opening
status: in-progress
owner: t1504-late-letter
area: kit
created: 2026-12-24
updated: 2026-12-24T20:52Z
parent: T972
---

## Goal

The launcher starts afresh each time it is closed: an empty field and every app.

Once in 52 runs its check found the field with the old letters while the list was fresh already (the run 51656213963, on x86_64). What came after it in that run was right, so the field was only a moment behind.

From reading the code, a worse case looks possible and has not been seen. The letters come from the native field, the word that the launcher was closed comes on another way. A letter that is still under way as it closes would then arrive after the reset, and nothing clears it: the next opening would begin with old text.

It is measured first. If it happens, a likely repair is to start afresh as the panel loses the keyboard too: that word comes on the same way as the letters, so after them.

## Done when

- [ ] Measured: the launcher is closed right after letters are typed, several hundred times, and how often text is left in its field a second later
- [ ] If it ever is: letters typed before the closing never show at the next opening, and letters typed right after an opening are never lost; each with a check that fails without the repair
- [ ] The check launcher.starts-afresh says which of the two it saw: a field a moment behind the list, or text that stays

## Log

- 2026-12-24T20:37Z assigned: t1504-late-letter
- 2026-12-24T20:37Z started
- 2026-12-24T20:37Z t1504-late-letter started: branch kit/t1504-late-letter from origin/main; step 1 is the measurement
- 2026-12-24T20:49Z Measured (jobs gh-51663144014 to gh-51663182628, 300 rounds each): letters typed 0 to 20 ms before closing stay in the field.
  - idle: 146 of 300 by the key, 171 by a press outside
  - two spinners: 249 and 248
  - pinned to two processors with two spinners: 300 and 300
  - controls, with the letters in the field before closing: 6 of 6 reset in every job
- 2026-12-24T20:52Z Kit coordinator: measured, and it is a real fault: with the launcher closed within 20 ms of the last letter, the letters stay for the next opening in about half of the rounds on an idle machine (146 and 171 of 300), and in nearly all on a busy one.
  - The first repair (start afresh as the field loses the keyboard) would have broken the mouse: a press on a tile takes the focus from the field, so the panel would start afresh before the release. No check presses with a pointer; three are added.
  - From the same reading, to be shown: after a press on a page dot, letters typed go nowhere today.
