---
id: T2524
title: Desktop: a screen reader is told that the launcher is away before it was ever opened
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:39Z
parent: T780
---

## Goal

The launcher is made ahead of its key and kept off the screen. A screen reader is told that everything in it is showing, until it has been opened and closed once.

Seen on 2026-12-29 in the 68th's whole run on x86_64 (52434920584), as a red line of the dock: `dock.a-screen-reader-is-told-that-it-is-away` found ten items by the names of our apps where there are four, and six of them showing while the dock was away.

By reading, not yet by a trial: the renderer's rule for a surface on no screen (T2450) waits for the compositor to say that it left its last one. The launcher has never been on any, so nothing is said of it. The check is green where it looks before the launcher is made.

The rule and the early launcher are both on `main` since before the 68th.

## Done when

- [x] Seen on a hosted runner: with the launcher made and not yet opened once, its rows are told as showing, in today's code
- [x] A layer surface that the compositor has put on no screen since it was made is told as not showing, until it comes on one; what is said as it comes is as today (the launcher's field, a notice, a question)
- [x] The dock's own check looks at the dock's items alone, and says the same whether the launcher is made or not

## Log

- 2026-12-29T03:03Z started
- 2026-12-29T03:03Z A correction to the goal's text: it is no matter of when the check looks.
  - Up to the 68th the launcher was made ahead only once every surface of the program was on the screen. With a dock that hides, one never is, so the launcher was made only at its key, and the dock's check never met it.
  - The memory question's piece (T2487, 30dc9b5cc0) repaired that, and since then the check is red each time, on both processors (52434920584).
  - With a dock that stays, as it is unless a person changes it, a screen reader has been told of the closed launcher all along, on main too. So the 68th makes nothing worse for the desktop as it comes.
- 2026-12-29T03:09Z The check is written, on kit/t2524-launcher-away (531744c69b): the dock's line, and the press on Mail after it, read the surface that the dock's bar is in. All surfaces of the program have one name on the bus.
  - Being tried on both processors: gh-52438425657 (aarch64), gh-52438438005 (x86_64). The new form, the old form, both with a launcher that is never made, and the new form with a dock that is not told that it left.
  - By reading, not yet seen: the cause may be another than the goal says. The compositor tells a kept panel that it is on the screen (launcher.rs, call_off_screen), and again right after it closes. The launcher would then be told as showing always, not only until it was opened once. The same job looks at that moment.
- 2026-12-29T03:33Z checked: Seen on a hosted runner: with the launcher made and not yet opened once, its rows are told as showing, in today's code
- 2026-12-29T03:33Z checked: The dock's own check looks at the dock's items alone, and says the same whether the launcher is made or not
- 2026-12-29T03:33Z The dock's check is right, on both processors: gh-52438425657 (aarch64), gh-52438438005 (x86_64), head 531744c69b. The part `dock`: 67 passed, 0 failed, 0 unjudged.
  - Seen beside it: the old form is red with the ten items, six of them showing; with a launcher that is never made both forms are green; with a compositor that does not tell the dock that it left, the new form is red.
  - Both jobs say 'failed': my script compared the red line's name without its colon. The lines themselves are as named beforehand.
  - The cause is another than the goal says. The launcher is told as showing before its first opening, after it closed, and after it closed a second time: 17 of its 19 objects each time, and no change of it is ever told.
  - The compositor tells a kept panel that it is on the screen (launcher.rs, call_off_screen), and so again right after it closes. A renderer's rule for a surface that was never on a screen would change nothing here. Asked of the coordinator before anything is built.
- 2026-12-29T03:33Z The check is read by the coordinator and joined into the desktop's 69th build. The repair is in the compositor, which tells a panel that it keeps ready off the screen that it is on it: for the 70th.
- 2026-12-29T04:17Z The repair is approved for the 70th, in the compositor: a kept panel is told that it entered and left each screen it is drawn for, and nothing after it closes. The check is in the 69th (9f764cc098).
- 2026-12-29T04:23Z The repair is on kit/t2524-kept-panels (7737ec56de), not yet proven: a kept panel is told enter and then leave for the output that it is drawn for, once, and again when the main screen goes. Two hosted jobs try it with and without the repair: gh-52448233188 (arm64), gh-52448252379 (x86_64).
- 2026-12-29T04:24Z Handed over unproven, as asked: kit/t2524-kept-panels (7737ec56de) is pushed, and kit-coordinator reads the two jobs. What each line must show is in the handoff file. The second Done-when item stays open until then.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T04:51Z assigned: t2524-switcher
- 2026-12-29T04:52Z t2524-switcher: by reading, the red line of the switcher is the check's: it reads all of the program's surfaces, and the menu bar's names the app in front ('two'). The check now reads the row's surface alone (288ddaef71). Tried with and without the repair, with the times: gh-52451974924 (arm64).
- 2026-12-29T05:04Z t2524-switcher: seen with the times (gh-52451974924, arm64): 'two' is in the menu bar's surface, the check's fault. Without the repair each app of the row is told showing 0 and then 1 again as the row goes, so the line now hears that too (e365c5c880). Final jobs: gh-52453587404 (arm64, 20 times, 3 more without the repair), gh-52453604029 (x86_64, 5 times).
- 2026-12-29T05:51Z t2524-switcher: switcher.heard green 20/20 (arm64, gh-52453587404) and 5/5 (x86_64, gh-52453604029), parts and steps green; typing-item.word red once on x86_64. Now running: red without the repair (gh-52459713140, arm64), typing-item 8 times with and 8 without (gh-52459721391, x86_64).
- 2026-12-29T06:18Z t2524-switcher, done, for kit-coordinator: kit/t2524-kept-panels at e365c5c880. switcher.heard red 3/3 without the repair, that line alone (gh-52459713140, arm64); typing-item 8/8 clean with and 8/8 without the repair on x86_64 (gh-52459721391).
- 2026-12-29T06:19Z The switcher's, the launcher's and the word list's panels are told of as not showing while they are kept away. Joined into kit/joint-70, green on both processors.
  - One line of the word list (typing-item.word) was red once on x86_64 and did not come back in 16 rounds: it is watched in the whole runs.
- 2026-12-29T06:19Z assigned: kit-coordinator
- 2026-12-30T05:39Z checked: Seen on a hosted runner: with the launcher made and not yet opened once, its rows are told as showing, in today's code
- 2026-12-30T05:39Z checked: A layer surface that the compositor has put on no screen since it was made is told as not showing, until it comes on one; what is said as it comes is as today (the launcher's field, a notice, a question)
- 2026-12-30T05:39Z done

## Result

A screen reader is no longer told that the launcher shows before it was ever opened. On main; read by the coordinator in main's own green runs 52678060022 (kit) and 52671021395 (desktop), both processor types.
