---
id: T1504
title: Launcher: a letter typed as it closes may be there at the next opening
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T23:09Z
parent: T972
---

## Goal

The launcher starts afresh each time it is closed: an empty field and every app.

Once in 52 runs its check found the field with the old letters while the list was fresh already (the run 51656213963, on x86_64). What came after it in that run was right, so the field was only a moment behind.

From reading the code, a worse case looks possible and has not been seen. The letters come from the native field, the word that the launcher was closed comes on another way. A letter that is still under way as it closes would then arrive after the reset, and nothing clears it: the next opening would begin with old text.

It is measured first. If it happens, a likely repair is to start afresh as the panel loses the keyboard too: that word comes on the same way as the letters, so after them.

## Done when

- [x] Measured: the launcher is closed right after letters are typed, several hundred times, and how often text is left in its field a second later
- [x] If it ever is: letters typed before the closing never show at the next opening, and letters typed right after an opening are never lost; each with a check that fails without the repair
- [x] The check launcher.starts-afresh says which of the two it saw: a field a moment behind the list, or text that stays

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
- 2026-12-24T22:06Z All eight measurements after the repair are read by the coordinator (300 rounds each, gh-51673374504 to gh-51673419415): letters typed as the launcher closes stay in 0 of 300 in every one, idle, busy, and pinned to two and to four processors. On main they stayed in about half of the rounds and more.
  - Another case is seen and its limit is being measured: closed and opened again within 20 ms and typed into in the same moment, the old letters stand before the new ones. None of the new ones is lost.
- 2026-12-24T22:15Z Repaired on kit/t1504-late-letter and proven; ready for the coordinator.
  - a shell surface now tells when it loses the keyboard, and the launcher starts afresh at that word; isFloatingPanel keeps the field's focus at a press
  - letters left from before a closing: 0 of 300 in each of eight runs (main: 146 to 300)
  - kit run 51670626722 on 635834f6e passed, x86_64 and macOS too; the head after it adds one comment line
  - reopened 100 or 200 ms after closing: 0 of 50 old letters, idle and pinned; at 50 ms pinned, 37 of 50, accepted by the coordinator
- 2026-12-24T22:15Z checked: Measured: the launcher is closed right after letters are typed, several hundred times, and how often text is left in its field a second later
- 2026-12-24T22:15Z checked: If it ever is: letters typed before the closing never show at the next opening, and letters typed right after an opening are never lost; each with a check that fails without the repair
- 2026-12-24T22:15Z checked: The check launcher.starts-afresh says which of the two it saw: a field a moment behind the list, or text that stays
- 2026-12-24T22:16Z assigned: kit-coordinator
- 2026-12-24T22:16Z Accepted by the coordinator, and in the fourteenth build (kit/joint-n2). The kit run 51670626722 is read whole: both processor types, both macOS versions, nothing failed.
  - The limit is measured (gh-51675344396): closed and opened again with letters typed at once, the old ones stay in 37 of 50 rounds at 50 ms on a machine held to two processors, and in none from 100 ms on. Idle they stay in none. It is accepted as it is.
- 2026-12-24T23:09Z done

## Result

On main in c89e009d0: the launcher starts afresh when its surface loses the keyboard, and a press on a page's dot leaves the field its focus; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
In 2,400 rounds at eight speeds no letter was left, against about half of the rounds before.
One limit stays, and is accepted: closed, opened and typed into again within 50 ms on a very slow computer, old letters can still stand before the new ones.
