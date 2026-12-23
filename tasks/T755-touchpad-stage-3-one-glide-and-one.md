---
id: T755
title: Touchpad, stage 3: one glide and one scroll distance in every app
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T11:18Z
---

## Goal

Stage 3 of the touchpad (D222; the design is desktop/compositor/docs/proposals/touchpad.md, section 10.1): the first stage a person feels.

The owner, 2026-12-23, answering T479: "Yes, build both".

- **One glide in every app.** After a flick the compositor glides for apps of other toolkits as it does for ours, and a finger put down stops it.
- **One distance.** A preset for each toolkit, kept in the compositor and applied to the touchpad only, so that the same movement of the fingers scrolls the same distance everywhere. The mouse wheel is not touched.

How a caught glide ends, as measured in T479: the stop at once, then the event that says fingers rest on the touchpad. GTK 3 ignores that event, so for its apps alone the stop is said 300 ms after the last movement. The page itself stands still at the touch in every app.

The engine takes its input from one small type, so that our own reading of the touchpad (stage 5) can feed it later without a change.

## Done when

- [ ] The design's section 7.4 says what stage 2 found, in place of the ending it had
- [ ] One place in the compositor says which toolkit a window belongs to and its preset, without a list of app names; an unknown one gets no correction, and that is said in the README
- [ ] Headless checks: a glide in each toolkit's window follows ours and adds none of its own, a touch stops it, a key press ends it, and each toolkit's distance is within 5% of ours where it has one factor (Qt Widgets and GTK 3 as close as measured)
- [ ] Our own apps scroll and glide exactly as before, by the checks that exist
- [ ] Tried on the laptop by the owner, and with one app installed from a store

## Log

- 2026-12-23T11:13Z started
- 2026-12-23T11:13Z Started. First the design's section 7.4 with what stage 2 found, on kit/t479-toolkits, then a proposal to the coordinator of how a window's toolkit is known without a list of app names. No code before their yes.
- 2026-12-23T11:18Z Section 7.4 is rewritten, not committed yet: writing it showed a gap in stage 2's result.
  - The check had recognized Chromium by its program's path, which holds the app's name, not by a library. Chromium's engine is linked into the program, so there is no library to go by, and every Electron app names that program differently. What was recognized for Electron was not recorded.
  - So 'the toolkit is known from its libraries' holds for GTK, Qt and Firefox, and is not shown for Chromium and Electron, whose distance is the furthest off (12).
  - One remote job now lists what each program has mapped, with Electron's program renamed. It also tries what 7.4 left open: a glide ended by a key or by the pointer moving, one that runs out in GTK 3 and Electron, and GTK 3's factor at four window heights.
