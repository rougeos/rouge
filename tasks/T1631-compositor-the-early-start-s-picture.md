---
id: T1631
title: Compositor: the early start's picture stays until the first frame, with no black in between
status: done
owner: t2411-drag-stop
area: kit
created: 2026-12-26
updated: 2026-12-29T07:42Z
parent: T217
---

## Goal

The base shows a picture of ours early in the start (D424, T217). When the compositor takes the screen over there is a moment of black.

Read the screen's present mode at the start and set none when it is already right. Draw the same file as the first frame: centered, in the screen's own pixels, not scaled, on black. Never show a frame with nothing on it.

What was read in the library for it is in specs/35, section 3. It belongs beside step 3 of T985, which rewrites how a screen is lit.

## Done when

- [x] A start on a virtual card whose screen is already lit in the right mode sets no mode, and its first frame is the early start's picture
- [x] No empty frame is shown at a start, seen in the pictures of a check
- [x] The base's coordinator is told, and has seen it in a boot

## Log

- 2026-12-28T19:11Z assigned: t2411-drag-stop
- 2026-12-28T19:11Z started
- 2026-12-28T19:14Z Read: specs/35, rouge-screen and the greeter's unit, our start (udev.rs, main.rs, shell.rs), the library at our pin, and the kernel's rule for a mode set (7.4). No code; a page goes to kit-coordinator first.
  - Found: the black is our own. A session that starts in front sets its output up with an empty first commit (udev.rs, set_up_managed without a scene), and draws its first real frame only after the rest of the start, the input devices included. A session that starts behind another one has its scene in that commit, so a sign-in has no black. The README says that nothing is committed before the first frame, which holds only for the second way.
  - Asked os-coordinator (#16933): times of a real start, the picture's file, and what is seen when no screen comes.
- 2026-12-28T19:16Z The page is with kit-coordinator, with three questions: the setup ends itself when its program has drawn nothing after 20 s; after a crash the cover and not the picture; a word on the screen by the base after 25 s. No code before the answer.
- 2026-12-28T19:17Z Agreed with kit-coordinator (#16957): the setup ends itself after 60 s without a picture; after a crash the cover; a word by the base after 25 s (asked of OS, #16958). To keep to: the file is read with fixed bounds, and the start never waits for it nor fails by it; if the card refuses the first commit with the picture, today's empty one is tried; the reader says how short a black it can miss.
  - Two open points sent (#16959 or near it): the file in the image has 8 bits, and the setup's unit never reaches its start limit with an end a minute.
  - Branch kit/t1631-picture, from main.
- 2026-12-28T19:19Z Agreed (#16960, #16963): the file is read with 8 bits and a palette, 24 or 32 bits. T2452 (os) has the word after 25 s, and 600 s with 5 ends for the setup's unit.
  - Found: READY=1 of the sign-in screen goes out before its first frame, right after the black commit. Proposed to tie it to the first finished frame, as a commit of its own.
- 2026-12-28T19:32Z Written, on kit/t1631-picture (8d8a87c7b): the first commit holds the picture (src/early.rs), the picture stays until the first finished frame, the setup ends after 60 s without one, and READY=1 of the sign-in screen waits for its first finished frame.
  - The check test/early-check.py: a stand-in lights a virtual card with the picture, every buffer that the card shows is copied and compared, and the kernel counts commits and mode sets beside it. Two rows in shown-check.py for sessions that go behind.
  - Its first run on a virtual card is under way; the faults come after it. READY=1 of the setup stays at 2 s (#16990).
- 2026-12-28T19:39Z First run on a virtual card (52369398330): the sessions' check is green with its two new rows, 19 of 19: a sign-in screen that starts behind another session is ready with no frame, and one that goes behind before its first finished frame is ready then.
  - The new check did not get as far as judging: its reader could not set the kernel's probes (a fault of the reader). Repaired; the second run (52370607217) has the faults after it.
  - On the code: clippy is clean with and without the check's hooks, 566 unit tests pass (gh-52369321842).
- 2026-12-28T19:54Z Third trial on a virtual card (52371645501): 60 checks pass, 19 fail; the faults waited for a green check.
  - Holds, with both renderers: the first frame is the picture, pixel for pixel; no mode is set when the screen is lit in the right one; no dark or black look; READY=1 comes with the first finished frame.
  - Fails, first cause: while the picture stands it is drawn a second time, into the second buffer, and `STATUS=shown 1` was said for that frame. Repaired: the word waits for the finished frame.
  - Second cause: the check counted commits of the console on another card. It now counts the compositor's only.
  - Third cause: the check expected one rounding of the cover's color, and the two renderers have one each.
  - The trial runs again, with a fifteenth fault for the word.
- 2026-12-28T20:01Z Fourth trial on a virtual card (52373162873): 77 checks pass, 2 fail; the word's own check is green (19 of 19).
  - The three causes of the third trial are gone.
  - The 2 that failed are the check's own: the setup's program was closed as the reading ended, so its last commit had no look after it. Corrected.
  - The work is cut anew from the main of the 65th as `kit/t1631-early`, three commits: the picture, `READY=1` by itself, the check.
  - A fifth trial runs on that branch (52374482200), with 15 faults after the check.
- 2026-12-28T20:32Z Fifth trial on a virtual card (52374482200), on `kit/t1631-early`: green, and all 15 faults red.
  - The picture's check: 79 pass, 0 fail, in 43 s. The word's check: 29 pass, 0 fail.
  - Each fault turned rows of its own part red: an empty first commit, the picture one pixel off, connectors reset at the start, `READY=1` or `STATUS=shown` too early, a setup that never ends, a start that waits for the file, and the rest.
  - The whole desktop check runs on the branch's head on both processors (52377389373).
  - Still open: a start seen on a real computer, with an image that has this in it.
- 2026-12-28T20:47Z checked: A start on a virtual card whose screen is already lit in the right mode sets no mode, and its first frame is the early start's picture
- 2026-12-28T20:47Z checked: No empty frame is shown at a start, seen in the pictures of a check
- 2026-12-28T20:47Z Ready to land: `kit/t1631-early` at c9e89d1937, four commits on the main of the 65th.
  - The whole desktop run is green on both processors (52377389373, 24 of 24 jobs, read by its lines). One job ran a second time, as its first download had hung.
  - Items 1 and 2 hold on a virtual card, on arm64, with both renderers. The one empty frame that is left is the second try, after a card has refused the picture.
  - Item 3 is open: the base's coordinator knows, and looks at it in a boot once an image has this in it.
- 2026-12-28T20:48Z Joined for the 66th build of the desktop (c9e89d1937): its whole desktop run is green on both processors (52377389373), and the 15 faults are red (52374482200).
- 2026-12-28T20:59Z On `kit/joint-66`. The times of two starts of the test PC, with an image that does not have this yet:
  - From the compositor's start to its first finished frame: 0.59 s and 0.56 s. From the kernel's first line: 4.5 s, both times.
  - `READY=1` came within 2 ms of that frame, so waiting for it should cost nothing there.
  - That image keeps the kernel's text on the screen, so it cannot show that the picture stays. Item 3 needs one that starts as the product images do.
  - Whether a real card sets a mode at the first commit is said in the journal of the first image that has this in it.
- 2026-12-28T22:39Z On the tree of the 66th build. Its whole run on the desktop's side is green on both processors; it lands when the last check of the framework's run is read.
- 2026-12-28T22:39Z blocked: Only item 3 is left: os-coordinator looks at it in a boot, with the first image that has kit/joint-66 in it and starts as the product images do. The code is finished and its checks are green.
- 2026-12-29T07:22Z Image 23 on the test PC: the first picture is put on the screen without a change of mode, in 1.9 ms; the whole start takes 18.2 s. Kit has the lines.
- 2026-12-29T07:42Z unblocked
- 2026-12-29T07:42Z checked: The base's coordinator is told, and has seen it in a boot
- 2026-12-29T07:42Z done

## Result

The base's coordinator saw it in a boot on the test computer: the first commit sets no mode, and it is on the screen with the early start's picture, so nothing flashes between the start and the sign-in screen.
