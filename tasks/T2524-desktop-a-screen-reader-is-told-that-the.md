---
id: T2524
title: Desktop: a screen reader is told that the launcher is away before it was ever opened
status: in-progress
owner: t2390-dock-windows
area: kit
created: 2026-12-29
updated: 2026-12-29T03:09Z
parent: T780
---

## Goal

The launcher is made ahead of its key and kept off the screen. A screen reader is told that everything in it is showing, until it has been opened and closed once.

Seen on 2026-12-29 in the 68th's whole run on x86_64 (52434920584), as a red line of the dock: `dock.a-screen-reader-is-told-that-it-is-away` found ten items by the names of our apps where there are four, and six of them showing while the dock was away.

By reading, not yet by a trial: the renderer's rule for a surface on no screen (T2450) waits for the compositor to say that it left its last one. The launcher has never been on any, so nothing is said of it. The check is green where it looks before the launcher is made.

The rule and the early launcher are both on `main` since before the 68th.

## Done when

- [ ] Seen on a hosted runner: with the launcher made and not yet opened once, its rows are told as showing, in today's code
- [ ] A layer surface that the compositor has put on no screen since it was made is told as not showing, until it comes on one; what is said as it comes is as today (the launcher's field, a notice, a question)
- [ ] The dock's own check looks at the dock's items alone, and says the same whether the launcher is made or not

## Log

- 2026-12-29T03:03Z started
- 2026-12-29T03:03Z A correction to the goal's text: it is no matter of when the check looks.
  - Up to the 68th the launcher was made ahead only once every surface of the program was on the screen. With a dock that hides, one never is, so the launcher was made only at its key, and the dock's check never met it.
  - The memory question's piece (T2487, 30dc9b5cc0) repaired that, and since then the check is red each time, on both processors (52434920584).
  - With a dock that stays, as it is unless a person changes it, a screen reader has been told of the closed launcher all along, on main too. So the 68th makes nothing worse for the desktop as it comes.
- 2026-12-29T03:09Z The check is written, on kit/t2524-launcher-away (531744c69b): the dock's line, and the press on Mail after it, read the surface that the dock's bar is in. All surfaces of the program have one name on the bus.
  - Being tried on both processors: gh-52438425657 (aarch64), gh-52438438005 (x86_64). The new form, the old form, both with a launcher that is never made, and the new form with a dock that is not told that it left.
  - By reading, not yet seen: the cause may be another than the goal says. The compositor tells a kept panel that it is on the screen (launcher.rs, call_off_screen), and again right after it closes. The launcher would then be told as showing always, not only until it was opened once. The same job looks at that moment.
