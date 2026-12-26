---
id: T1555
title: Windows: a menu that a browser opens on the press brings its window forward at once
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T23:52Z
parent: T275
---

## Goal

A press on a window that is not in front goes to its app first, and the window comes forward when the button is let go, or at once if the app answers the press with a menu (D213).

The compositor knows such a menu by its grab. A browser built on Chromium takes no grab for the menu of its page, so its window comes forward only at the release: with the button held, the menu stands over a window that looks inactive, and the menu bar names another app or none.

Found on the test PC on 2026-12-25 by the OS coordinator, with the log of the grabs on. Nothing is lost by it: the menu works, held and clicked.

A design to try: a popup that the window's own app shows while the press is still held counts as the answer, grab or none. A tooltip and the start of a drag are the cases to keep out.

## Done when

- [x] With the button still down, a window behind whose app opens a menu without a grab is in front, looks active and is named in the menu bar
- [x] A drag out of a window behind still leaves it behind, and a tooltip that was up before the press brings no window forward
- [x] Checked with a real browser on the test PC

## Log

- 2026-12-25T20:43Z assigned: t1555-menu-forward
- 2026-12-25T20:43Z started
- 2026-12-25T20:43Z Handed out together with T1551 to a new agent: two small repairs in the compositor, on one branch (kit/t1555-menu-forward). It sends a plan first: what exactly counts as the app's answer to the press, and what is kept out.
- 2026-12-25T20:45Z Plan sent to kit-coordinator: a popup made during the held press by the pressed window, at its first picture, brings the window forward. Waiting for the answer before code.
- 2026-12-25T20:45Z Plan accepted. The app's answer to the press is a menu of that very window, asked for after the press and shown while the button is still down. What was there before the press, another window's, and one shown in a drag count for nothing.
  - Not told apart from a menu: a tooltip or a slider's value that an app shows only after the press, while it is held. The window then comes forward while the button is down instead of at its release.
- 2026-12-25T20:50Z Both repairs committed on kit/t1555-menu-forward (6f3e415bb T1555, c4fccd4d9 T1551). One hosted job started: the new checks on main's compositor first, then clean on both painters, then 13 faults, then clippy.
- 2026-12-25T21:12Z Clean in the first hosted job (gh-51846169382) for its own lines, and red on main where it should be. Each of its five faults turns the expected lines red: no answer without a grab, answered at the asking and not the showing, any popup counts, another window's counts, one shown after the release counts. The whole desktop run is still to come.
- 2026-12-25T21:16Z On the desktop's next joint tree (kit/joint-t, 476557362: main, T1560, the check repairs of T1512 and T423, T1555 and T1551). The whole kit run 51849175120 and the whole desktop run 51849178217 are started on it, both processor types.
- 2026-12-25T21:30Z Proven on the branch (34dc1e2b2). Every new line of first_click passes; each of 6 faults turns its own lines red: not hooked 3, acted on when asked 1, any popup counts 4, no window compare 2, a drag keeps waiting 2, remembered past the release 1. Not done: a real browser on the test PC.
- 2026-12-25T21:31Z reworded item 2 of 'Done when'; it was: A drag out of a window behind still leaves it behind, and a tooltip brings no window forward
- 2026-12-25T21:31Z checked: A drag out of a window behind still leaves it behind, and a tooltip that was up before the press brings no window forward
- 2026-12-25T21:31Z The coordinator read the code and the runs, and accepts it. The steps first_click, popup_grabs and popup_keyboard are clean on both painters, and six deliberate faults turn their lines red (gh-51846169382).
  - The second item is reworded to what holds: a tooltip or a slider's value first asked for after the press, while the button is still down, does bring the window forward. It cannot be told from a menu.
  - Left: the whole runs on the joint tree, and a real browser on the test PC. That the menu bar names the window is looked at there.
- 2026-12-25T21:31Z assigned: kit-coordinator
- 2026-12-25T21:35Z The joint tree's desktop run 51849178217, read on every part, both processor types: 6,588 checks passed and 2 failed on each. Both are older lines of T1484 that expected an app to hear nothing when its drag is refused; since T1551 it is told at once.
  - The check now tells the two apart: a refusal is told as the drag is asked for, a drag that began only when it is dropped (5c3cd5afc). The whole desktop run starts again on that tree; the kit run goes on, as nothing of it changed.
- 2026-12-25T22:34Z On main in ed6cd2d95; kit run 51849175120 and desktop run 51856039379, read job by job.
  - Left: a real browser on the test PC, with the menu bar naming the window (items 1 and 3), at the system image's next pin.
- 2026-12-25T23:52Z Tried by OS on a real machine with a real browser, in an image with the nineteenth build. The browser stood behind another app; the right button was pressed on its page and held. The window came forward with its menu, the menu bar named it, and it stayed so after the release. The same with nothing focused before.
- 2026-12-25T23:52Z checked: With the button still down, a window behind whose app opens a menu without a grab is in front, looks active and is named in the menu bar
- 2026-12-25T23:52Z checked: Checked with a real browser on the test PC
- 2026-12-25T23:52Z done

## Result

On main since the nineteenth build (b7b9d52fb): a window behind comes forward when its app shows a menu under the held press, also when the app takes no pointer grab, as browsers do. Seen with a real browser on a real machine.
