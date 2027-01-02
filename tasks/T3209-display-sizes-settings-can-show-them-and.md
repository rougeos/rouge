---
id: T3209
title: Display sizes: Settings can show them and change them
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:03Z
parent: T372
---

## Goal

The Screen page of Settings shows the sizes a display really has, and choosing one changes the display.

The compositor knows the sizes (T3204, D285) but only tells them to its own test socket, and Settings has no way to choose one.

Proposal from T3204's work, to be agreed with OS and Apps first:

- Reading: the compositor writes each screen's sizes, the one it is at and the default to a small file in the session's own folder. The system helper gives it to Settings, as it does for other settings
- Choosing: the helper writes the choice beside the other desktop settings, and the compositor watches that file and applies it. Taking the choice away means the default
- One writer: only the helper writes the kept size then, so the two cannot overwrite each other

What the sign-in window follows when accounts differ stays with T3110.

## Done when

- [ ] Settings is told, for each screen, the sizes it is offered, the one it is at and which is the default, and hears of a change at once
- [ ] A size chosen in Settings is applied at once and is there at the next start; going back to the default keeps nothing
- [ ] One program alone writes the kept size, and no sandboxed app can change a screen's size
- [ ] A size that cannot be drawn is refused with a reason, and the screen stays as it was
- [ ] Checked on both processors, and tried on the M1 Air from Settings

## Log

- 2027-01-02T08:17Z Apps agrees with the plan and says what the page needs:
  - For each screen: a name for it that stays the same after unplugging, its sizes, the default, the size now and the one chosen.
  - The size now and the one chosen are kept apart, so that Settings shows a new size only once the screen has it.
  - A size that fails leaves the screen as it is, with the reason.
  - Waiting for OS's answer on the helper. Starts after T3204 is on main.
- 2027-01-02T08:17Z OS agrees: the system helper is the writer, no change in the base is needed, and Kit writes both parts.
  - A choice is kept for the screen itself, not for the plug it is on, so another monitor there does not get it.
  - The compositor takes a chosen size only if it offers it for that screen.
  - Nothing is open any more; it starts once T3204 is on main.
- 2027-01-02T08:35Z started
- 2027-01-02T08:37Z Agent started on the compositor, helper and reader parts. Design: the compositor publishes each screen's sizes in the session's folder; the helper alone writes the choice, keyed by an opaque id of the monitor.
- 2027-01-02T09:03Z Compositor, helper and reader written and pushed to kit/t3209-size-setting at 7dc8f7446e; the desktop and kit runs and a local check are going.
