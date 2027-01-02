---
id: T3209
title: Display sizes: Settings can show them and change them
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:55Z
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

- [x] Settings is told, for each screen, the sizes it is offered, the one it is at and which is the default, and hears of a change at once
- [x] A size chosen in Settings is applied at once and is there at the next start; going back to the default keeps nothing
- [x] One program alone writes the kept size, and no sandboxed app can change a screen's size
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
- 2027-01-02T10:04Z First kit run on 7dc8f7446e: all parts green but one memory figure of several windows (behaviour-2, not code of this task); its failed jobs are run again. The compositor run on 058dcc2580 is going.
- 2027-01-02T10:19Z Compositor run on 058dcc2580: arm64 8 of 8 parts passed. The x86_64 run is started.
- 2027-01-02T10:31Z Compositor run 53283703637 on 058dcc2580: arm64 and x86_64, 8 of 8 parts each.
- 2027-01-02T10:35Z checked: Settings is told, for each screen, the sizes it is offered, the one it is at and which is the default, and hears of a change at once
- 2027-01-02T10:35Z checked: A size chosen in Settings is applied at once and is there at the next start; going back to the default keeps nothing
- 2027-01-02T10:35Z checked: One program alone writes the kept size, and no sandboxed app can change a screen's size
- 2027-01-02T10:35Z Ready for the outside readings: kit/t3209-size-setting at 058dcc2580.
  - Compositor run 53283703637: arm64 and x86_64, all parts passed. Kit run 53275871747 (on 7dc8f7446e; the later commits are the compositor's alone) passed after its failed jobs were run again.
  - Open for the coordinator: a size chosen that the screen is not offered leaves the screen at its default (OS's rule), not as it was (item 4's wording). Not tried on the M1 Air.
- 2027-01-02T10:35Z Built at 058dcc2580; the compositor's checks pass on both processors (53283703637), the library's on arm64 (53275871747, one memory check of several windows passed only at the repeat).
  - Before it lands: both outside readings, and the base system's word on what a live change does when a size is refused (the coordinator wants the screen to stay as it is).
  - Not tried on a real computer.
- 2027-01-02T10:55Z Coordinator's change: a live change is shown first and kept second. Chosen way: the helper asks the compositor in a wish file in the session's runtime folder (apps in a sandbox have no such folder), waits a bounded time for the answer and keeps the choice only on 'applied'. Being built and tested.
