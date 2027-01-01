---
id: T3043
title: Terminal: no empty picture as a tab closes
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T18:10Z
---

## Goal

As a terminal goes away (a tab closed, a page left), its view can show one picture without its text before it is gone. A person sees a short empty flash.

Seen once, in the check of every canvas entry's first frame: from the entry Terminal to Terminal panels, the first picture was still the old page, with the terminal empty (run 53133145554, arm64). The same code is on main.

The likely cause: the terminal is closed on a way of its own, and the picture that no longer has its view comes a moment later.

## Done when

- [x] A terminal keeps its text in every picture until its view is gone, with a check that was red before
- [x] Looked at in Terminal: a tab closed beside another, and the last tab of a window

## Log

- 2027-01-01T12:01Z started
- 2027-01-01T12:02Z Checks pushed first on kit/t3043-terminal-last (b8b2be5dc9), then the repair (9ec621a7e1). Running both on hosted runners: the first should fail, the second pass.
- 2027-01-01T12:07Z Red confirmed on a hosted arm64 runner: without the repair the check fails at 'the first frame after the close'. With the repair the only failure was the check's own last step (removal done past the app's batch path); changed and running again.
- 2027-01-01T12:11Z The two new checks pass on a hosted arm64 runner (run 53136189653, 19 terminal checks, 0 failed, with the engine). Repeats of the first-frame check for Terminal and Terminal panels under load are running.
- 2027-01-01T12:16Z First-frame repeats, Terminal and Terminal panels under load: 160 switches each, old code and new, arm64 and x86_64: 0 bad in all four (runs 53135667230, 53135683837, 53135698750, 53135712977). The old code did not show it either, so the red-then-green check is the proof, not the repeats. Kit run on the branch: 53136774107.
- 2027-01-01T12:52Z Kit run 53136774107 on kit/t3043-terminal-last: conformance-frames (first frames), pictures, unit-rust and the other behaviour shards pass on arm64; three reds, none from this change: Software's tests (repaired by cf15b0683c, newer than this branch's base), one Files test in unit and files-restore back (T3057), both also on joint-91 (53135453924). x86_64 jobs did not start after the arm64 red. Not looked at in the Terminal app itself.
- 2027-01-01T12:52Z checked: A terminal keeps its text in every picture until its view is gone, with a check that was red before
- 2027-01-01T12:52Z Read by the coordinator and joined into desktop 92. The check was red on the old code and green with the repair. Left: closing a tab and the last tab in Terminal, seen on an image with 92
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T18:01Z Image 42, x86_64 hosted (run 53175958914): 24 pictures in 0.9 s as a tab was closed by its cross beside another, and as the last tab's window was closed: the text is there in every picture, also in the window's fade. No empty picture. Right.
- 2027-01-01T18:01Z checked: Looked at in Terminal: a tab closed beside another, and the last tab of a window
- 2027-01-01T18:10Z checked: Looked at in Terminal: a tab closed beside another, and the last tab of a window
- 2027-01-01T18:10Z done

## Result

Seen on image 42 in Terminal: a tab closed beside another and the last tab of a window show no empty picture.
