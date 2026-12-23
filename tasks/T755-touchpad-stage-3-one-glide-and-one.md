---
id: T755
title: Touchpad, stage 3: one glide and one scroll distance in every app
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T12:41Z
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
- 2026-12-23T11:42Z Section 7.4 and the write-up are on kit/t479-toolkits (46f5114fa, [skip ci]), ready to land, with new measurements from the arm64 build machine. No product code yet: how a toolkit is known is proposed to the coordinator.
  - Chromium and Electron map the engine's own data file (chrome_100_percent.pak), also with Electron's program renamed. So no app's name is needed. This corrects stage 2, whose check had matched Chromium's program by its path.
  - Our glide ended by a key: with the stop at once every toolkit but Qt glides on by itself; with the stop after 300 ms none does (4 tries each).
  - Ended by the pointer moving during those 300 ms: Chromium and Electron still glide (4 of 4), the others do not. Open for a mouse.
  - A glide that runs out: GTK 3 and Electron add nothing to speak of (18 points at most).
  - GTK 3's factor follows the height of what scrolls: 3.4, 5.0, 6.3 and 7.9 at 200, 350, 500 and 700 points.
  - Not run on the remote machine: it had 14 GB free and a run needs 15.
- 2026-12-23T11:45Z The coordinator said yes to how a toolkit is known, with conditions; the code starts on kit/t755-one-scroll.
  - The files a client's process has mapped are read once, on a thread of its own, at its first window. That window's first configure waits 100 ms at most; a late answer means unknown for good. The mark is a file's name, never its folder.
  - To show: what this costs the first window of our own apps against today, and one app in a sandbox whose files are under other paths. Beside the rule: an app can only lie about itself, and only its own scrolling changes.
  - An unknown toolkit, and an app with both Qt libraries, stay exactly as today.
  - GTK 3's factor by the window's height, held between the two ends measured (3.4 and 7.9).
  - A glide ends as at a touch when the touchpad itself moves the pointer. For a mouse, endings are tried on Chromium first.
- 2026-12-23T12:41Z The distance half and the glide are written on kit/t755-one-scroll, not pushed yet; the checks on real toolkits are next.
  - The toolkit is known from the files the app's process has mapped, before its first window opens. Checked with stand-ins on both renderers: each toolkit's scroll is divided by its factor, a mouse wheel is untouched, and an unknown app gets what it got before.
  - What that costs a window's opening: 0.1 ms becomes 0.3 ms for a small program and 0.8 ms for one with 300 libraries (medians of 100, on a loaded arm64 build machine). A program that cannot be read holds its own window back 100 ms and nobody else's.
  - The glide's curve and the rule for which lifts glide are a small crate of plain arithmetic, desktop/touchpad/glide. It passes the framework's own recorded cases: 80 lifts and 22 flicks.
