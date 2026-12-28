---
id: T619
title: Menu bar: its Wi-Fi and battery glyphs into the icon set, and its clock as a control
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-26T14:14Z
preview: canvas kit/t619-sound-twins: Menu bar: the speakers, today and proposed
---

## Goal

Found in the notifications round (T203), 2026-12-23: the menu bar's Wi-Fi fan and its battery glyph, both validated by the owner in T430, are drawn inside the bar's own files and are not in the icon set. A prototype that shows the bar had to copy them, and the notification column's own tiles still show the icon set's older Wi-Fi and battery.

Also: the bar's clock is plain text. Once the notification column opens from it (T203) it must be a control, with a pressed and an open state and a place for the Do Not Disturb glyph.

## Thread

- 2026-12-24T00:44Z agent, iteration 1: The volume overlay's speaker becomes one drawing at every level: the crossed one and the one with a single wave get slightly thicker lines and a slightly larger body.
  - Why: the speaker with two waves already has that weight, so today the body grows a little when the volume passes from one wave to two.
  - To look at: today on the left, proposed on the right, at the overlay's size and eight times larger. At the overlay's size they are hard to tell apart.
  - I recommend the proposed ones. Is that a yes?
- 2026-12-26T11:03Z owner: Yes, ship it.
- 2026-12-26T11:03Z agent, state: seen

## Done when

- [x] The Wi-Fi fan (with its levels) and the battery glyph (drawn to its level) are in the icon package; the bar and the prototypes use them; the copies are gone; the bar's pictures do not change
- [x] The bar has a clock as a control: with the real notifications column, T1599, which it opens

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
- 2026-12-24T00:35Z The speakers are side by side in an entry on kit/t619-sound-twins, "Menu bar: the speakers, today and proposed" (gh-51473945620). It waits for the owner's look.
  - What it shows: today the one-wave and the crossed speaker are a little lighter than the two-wave one, which already is a twin. With the twins all three have the same body.
  - skip-back's filled twin was the right shape, but not the file its source builds: replaced by the built one, no picture changes.
- 2026-12-24T00:44Z preview: canvas kit/t619-sound-twins: Menu bar: the speakers, today and proposed
- 2026-12-24T00:44Z Posted to the owner as iteration 1: the speakers, today and proposed, with the recommendation to take the proposed ones.
  - The first part and skip-back's repair go into the coordinator's next tree; the speakers only after the owner's word.
- 2026-12-24T05:05Z The battery glyph and the clock as a control are on main in 2351a60d4. The speakers wait for the owner's look.
- 2026-12-26T11:03Z The owner, in the thread (2026-12-26T11:03Z): "Yes, ship it." The proposed speakers are taken.
  - Next: main merged into the branch, the comparison entry removed, the checks run, then the head goes to the coordinator.
- 2026-12-26T11:04Z Main (6beff9b31) is merged into kit/t619-sound-twins and the comparison entry is gone: 87e48df28.
  - Main's brightness and keyboard light in the overlay stay as they are; only the speaker changes.
  - The icon package's 11 tests pass on the Mac.
  - Two hosted jobs run: the pictures against main and the types (gh-51938579767), the menu bar's behavior part and the plain tests (gh-51938585146).
- 2026-12-26T11:07Z The speakers are ready to land: kit/t619-sound-twins 87e48df28, main (6beff9b31) merged in.
  - Pictures against main, arm64: only the speaker's pixels change, as many as in the version the owner saw. The other pictures are the same byte for byte, brightness and keyboard light included (gh-51938579767).
  - Types pass, and the generated icon files are the ones committed.
  - Menu bar behavior part: 27 pass, 0 fail, one known (T577). Plain tests of icons, components, style and intl pass (gh-51938585146).
  - Not run: x86_64, macOS and the other behavior parts; they come with the coordinator's run.
- 2026-12-26T12:47Z No work of mine is open here: the speakers (87e48df28) wait for the coordinator's next build and are not on main yet.
  - What the clock opens is left after that, and belongs to T203's round.
- 2026-12-26T14:14Z checked: The Wi-Fi fan (with its levels) and the battery glyph (drawn to its level) are in the icon package; the bar and the prototypes use them; the copies are gone; the bar's pictures do not change
- 2026-12-26T14:14Z reworded item 2 of 'Done when'; it was: The bar's clock is a control with its states, drawn as the owner settles it in T203; nothing opens from it until that round says so
- 2026-12-26T14:14Z checked: The bar has a clock as a control: with the real notifications column, T1599, which it opens
- 2026-12-26T14:14Z done

## Result

On main in 49a01ff0a: the battery, the speakers and the Wi-Fi mark are one set of drawings, used by the menu bar, the prototypes and any app, as the owner approved; the whole runs 51953988217 (kit) and 51949990269 (desktop) read job by job.
- The clock as a control moved to T1599, the real notifications column, since the column opens from it.
