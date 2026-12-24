---
id: T619
title: Menu bar: its Wi-Fi and battery glyphs into the icon set, and its clock as a control
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-24T00:33Z
---

## Goal

Found in the notifications round (T203), 2026-12-23: the menu bar's Wi-Fi fan and its battery glyph, both validated by the owner in T430, are drawn inside the bar's own files and are not in the icon set. A prototype that shows the bar had to copy them, and the notification column's own tiles still show the icon set's older Wi-Fi and battery.

Also: the bar's clock is plain text. Once the notification column opens from it (T203) it must be a control, with a pressed and an open state and a place for the Do Not Disturb glyph.

## Done when

- [ ] The Wi-Fi fan (with its levels) and the battery glyph (drawn to its level) are in the icon package; the bar and the prototypes use them; the copies are gone; the bar's pictures do not change
- [ ] The bar's clock is a control with its states, drawn as the owner settles it in T203; nothing opens from it until that round says so

## Log

- 2026-12-23T05:11Z Also found in the notifications round: the prototypes' black bar clears the screen's corner by moving its first and last items to 17.9 pt from the edge, where the real bar uses a fixed 16 pt. Left as it is in the entries the owner is judging; settled here when the prototypes and the bar share their pieces.
- 2026-12-23T06:37Z T554 is joined into this task. It adds the sound glyph with its levels and muted, and the states Settings, the control center and the lock screen need.
- 2026-12-23T07:20Z The owner asked for the Wi-Fi icon on its own, 2026-12-23: it moves to T676, with its signal levels.
  - This task keeps the battery and sound glyphs and the bar's clock.
- 2026-12-24T00:18Z assigned: t656-app-package
- 2026-12-24T00:18Z started
- 2026-12-24T00:24Z The first part is written: the battery's drawing is in the icon set (batteryLevel), the clock can be pressed.
  - The battery's path is the same as before at every level, checked in plain code (1,230 cases).
  - A hosted job compares the bar's pictures before and after (gh-51472578640).
- 2026-12-24T00:27Z The bar's pictures are byte for byte the same before and after the battery's move and the clock's control: 10 of 10 at scale 1 and at 2 (gh-51472578640, arm64). The clock as a control at rest draws the same pixels as the text.
  - The speaker by its level is on a branch of its own: the filled twins make the crossed speaker's cross a little heavier, so it is a change of look and waits for a word.
- 2026-12-24T00:29Z The first part's checks passed on a hosted runner (gh-51473168417, arm64): the menu bar's behaviour part 18 of 18, with one KNOWN that is T577's; the plain tests of the icons, components, style and intl.
  - It waits for the coordinator: the head to land, and the word on the speakers' change of look.
- 2026-12-24T00:33Z Read whole and accepted: it is in the seventh tree. Types and plain tests pass there; its full run comes with that tree.
