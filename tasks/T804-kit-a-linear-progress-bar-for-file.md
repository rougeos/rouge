---
id: T804
title: Kit — A linear progress bar for file transfers
status: in-progress
owner: t804-progress
area: kit
created: 2026-12-23
updated: 2026-12-26T15:27Z
blocked: Waits for the twenty-eighth build, whose full checks run now; then the iteration for the owner is posted.
waiting: the owner
parent: T797
preview: canvas main: Progress bar
---

## Goal

A Files copy dialog needs determinate progress for 42 of 100 MB and an honest pending state while counting a folder. The current inventory lacks a linear progress control. T797 can use a candidate for the design round.

## Thread

- 2026-12-26T15:27Z agent, iteration 1: The new progress bar is on main. In the preview, the two bars at the top get a new share once a second, at 160 and 400 points wide. The switch under them makes the total unknown.
  - The bar now moves without stopping between updates. It stays one update behind, so it never shows more than has been copied.
  - While the total is unknown, a segment crosses at one speed and the next comes in as it leaves.
  - If the preview is slow to open at first, its build for the Mac may still be in the making, for about 15 minutes.
  - Two questions for you. Does the movement of the known share feel right? And while the total is unknown, is the speed and length of the segment right?

## Done when

- [x] Give a short accessible example with a localized label, a fraction and an unknown total. Respect reduced motion and avoid announcing every byte.
- [ ] Coordinate the draft with T797. Check both themes, zero, full and unknown states after design review.

## Log

- 2026-12-23T12:24Z assigned: t194-overlays
- 2026-12-23T12:28Z started
- 2026-12-23T12:30Z A draft for T797's design round: ProgressBar, branch kit/t804-progress-bar at 3e651e15a, TSX only, so no build is needed to see it.
  - Props: label, value (0 to 1, or undefined while the total is not known), testID.
  - Drawn off screen in light and dark: not known, none, a little, 42%, 99%, done. Not looked at in motion.
  - With reduced motion loops stop: the segment rests outside the track, so that it never reads as a share.
  - Left for after the design is right: a role for progress in the core (it is a group with a range today), its checks, the document and the changes entry.
- 2026-12-23T12:30Z preview: canvas kit/t804-progress-bar: Progress bar; Progress bar: count, then copy
- 2026-12-26T13:01Z assigned: t804-progress
- 2026-12-26T13:01Z Took over. Branch kit/t804-progress-2 from origin/main with 3e651e15a. Reading the renderer's animation support before changing anything.
- 2026-12-26T13:03Z Read the renderer. Its slide loop is a one-way sweep on ease-in-out that wraps, so the draft's comment (to the far end and back) is wrong. From the code, the segment is near or past the track's ends for about a third of each period, and with reduced motion it rests at the middle of the track, where it reads as a share. To be measured from drawn frames before any change.
- 2026-12-26T13:10Z Step 1 (TSX alone) on kit/t804-progress-2 at 6d57eec8e: the fill goes on a straight line to each new share; unknown total is two segments on the loop there is today; check packages/components/test/progress_bar.py. Running as hosted job gh-51952388159, with the draft and four faults. The linear loop and the role (Rust) follow as step 2.
- 2026-12-26T13:24Z Step 1 done at the head of kit/t804-progress-2.
  - Clean: 11 PASS, 0 FAIL (jobs gh-51952916978, gh-51953621994).
  - The draft, measured: the fill stood still between updates; under 16 pt of segment for 187 to 287 ms each pass; with reduced motion its segment rested at 30 to 70 percent of the track, as a share would.
  - Now: at least 3.48 pt gained in every 100 ms between updates; under 16 pt for 32 ms at most; reduced motion leaves the tinted track alone.
  - Faults seen caught: fill jumps, overshoot, a falling share moved, one segment, unclipped, segments made anew at a render, and the taken-over draft.
- 2026-12-26T13:24Z preview: canvas kit/t804-progress-2: Progress bar
- 2026-12-26T13:31Z Step 1 is read and accepted for the twenty-eighth build: the bar moves evenly between two measured shares, and while the total is not known two segments cross without a gap. Its checks passed twice in a row on a hosted runner, and all seven faults put in were caught.
- 2026-12-26T13:38Z Step 2 done on kit/t804-progress-2: a slide loop can be linear, the core has the role progressbar, the bar uses both.
  - Job gh-51954813554: kit-core tests pass with the interface list it wrote; clean 14 PASS, 0 FAIL.
  - Unknown total: 373 to 374 pt/s throughout; the eased loop put back gave 49 to 636 and failed; the group role put back failed both role lines.
  - Not run: a kit workflow run, macOS, the macOS accessibility role. The Mac's native module waits for the coordinator's word.
- 2026-12-26T13:38Z checked: Give a short accessible example with a localized label, a fraction and an unknown total. Respect reduced motion and avoid announcing every byte.
- 2026-12-26T13:39Z Step 2 is read and accepted too: the bar crosses at one speed while the total is not known, and a screen reader is told that it is a progress bar. Both steps go into the twenty-eighth build; the owner sees it from there.
- 2026-12-26T15:19Z blocked: Waits for the twenty-eighth build, whose full checks run now; then the iteration for the owner is posted.
- 2026-12-26T15:26Z On main in 4d1679ffb: the library's progress bar moves evenly between two shares and shows an unknown total without a jump. The owner sees it in this task's thread next.
- 2026-12-26T15:26Z preview: canvas main: Progress bar
- 2026-12-26T15:27Z On main in 4d1679ffb. Preview set to main, entry Progress bar; iteration posted for the owner.
