---
id: T1551
title: Compositor: a drag begun inside an open menu starts
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T23:52Z
---

## Goal

An app's menu is open, and the person presses on something in it and drags it out: a bookmark from a browser's bookmarks menu is the usual case. On our desktop nothing happens.

Seen in a trial with our test client (hosted job gh-51791303705), on main's compositor and on T1550's branch alike. The app asks for the drag, no window is entered, nothing is dropped, and the app is not told that its drag was refused.

A drag from a window works, and so does one begun with the press that opened the menu.

The likely reason, read in the library's source and not yet shown: it allows a drag only for the press that began the pointer's current grab. While a menu is open that grab is the menu's own, so a later press inside the menu never matches.

No real browser has been tried yet.

## Done when

- [x] A drag begun by a press inside an open menu enters the window under the pointer and drops there, in the headless check, on both painters; the check is red on the compositor before the repair
- [x] A drag asked for with a press that is over, or with another app's press, is still refused, and the app is told so
- [x] Tried once with a real browser: a bookmark dragged out of its menu

## Log

- 2026-12-25T20:43Z assigned: t1555-menu-forward
- 2026-12-25T20:45Z started
- 2026-12-25T20:45Z Plan accepted: the request for the drag is looked at before the library sees it. A press that is still down, on the surface the drag names, begins the drag although a menu holds the pointer; the menu stays open, keeps the keyboard and still closes by a press outside after the drag. A request that matches no press is refused and the app is told.
  - First the cause is to be shown on main.
- 2026-12-25T20:50Z started
- 2026-12-25T20:50Z Repair committed on kit/t1555-menu-forward (c4fccd4d9). Hosted job gh-51846169382 runs the new step menu_drag on main's compositor first (the cause, shown), then with the repair and with each part taken out.
- 2026-12-25T21:12Z The cause is shown on main (hosted job gh-51846169382): with a menu open, a drag begun by a press inside it is asked for and nothing happens, and the app is not told. With the repair it enters the other window and drops there, the menu stays, keeps the keyboard and closes by a press outside.
  - One line is still red in the clean run, on both painters (a drag with the press that opened the menu); the agent is on it. One of the deliberate faults did not build.
- 2026-12-25T21:16Z On the desktop's next joint tree (kit/joint-t, 476557362: main, T1560, the check repairs of T1512 and T423, T1555 and T1551). The whole kit run 51849175120 and the whole desktop run 51849178217 are started on it, both processor types.
- 2026-12-25T21:30Z Cause shown: with main's compositor the library refuses the drag (9 refusals in its log), and the new step menu_drag is red.
  - Clean on both painters with menu_drag, held_menu, drag_picture: 683 passed, 0 failed. Each fault is caught by its own lines; clippy passes.
  - The one red line of the first run was the check's own count (one drop told twice to a client with two data devices), repaired.
  - Read only, not checked: a finger's grab (no touch in the check), a stuck app. Not tried with a real browser.
- 2026-12-25T21:31Z checked: A drag begun by a press inside an open menu enters the window under the pointer and drops there, in the headless check, on both painters; the check is red on the compositor before the repair
- 2026-12-25T21:31Z checked: A drag asked for with a press that is over, or with another app's press, is still refused, and the app is told so
- 2026-12-25T21:31Z The coordinator read the code and the runs, and accepts it (34dc1e2b2).
  - Clean on both painters: 683 checks of the steps menu_drag, held_menu and drag_picture (hosted job gh-51848720534). Red on main where it should be (gh-51846169382).
  - Seven deliberate faults each turn their own lines red. In the hosted job the rows after the first one piled up and count for nothing; they were run again on the build machine, clippy too.
  - A change to know of: a drag asked for that no press answers is now told it is canceled; before, nothing was said.
  - Not checked: a finger's drag, an app that hangs meanwhile, a locked screen (read only), a real browser.
- 2026-12-25T21:31Z assigned: kit-coordinator
- 2026-12-25T21:35Z The joint tree's desktop run 51849178217, read on every part, both processor types: 6,588 checks passed and 2 failed on each. Both are older lines of T1484 that expected an app to hear nothing when its drag is refused; since T1551 it is told at once.
  - The check now tells the two apart: a refusal is told as the drag is asked for, a drag that began only when it is dropped (5c3cd5afc). The whole desktop run starts again on that tree; the kit run goes on, as nothing of it changed.
- 2026-12-25T21:54Z The rewritten check holds (hosted job gh-51851430772: three clean rounds, and red when a refusal is not told or when every drag is refused). The whole desktop run 51851433848 on 5c3cd5afc: green in seven of eight parts, one line red in arm64 part 2, "a menu closed by its app as the drag begins leaves the drag on". It was green in every round before.
  - In that round the pointer still belonged to the app after the drag was asked for, so no drag had begun.
  - A guess, not shown: the check's own client asked before it had heard of the press, and named the older one. A hosted job repeats it 40 times with that written down, 40 times with the client hearing the press first, and once each with the delay made on purpose. Nothing lands before it is read.
- 2026-12-25T22:15Z The red line of run 51851433848 is the check's own, shown both ways (hosted job gh-51855018754).
  - As it was, under load: 2 of 42 rounds red with exactly that line, and in both, and only there, the check's client had asked with an older press's serial. With the press sent 15 ms late on purpose: 3 of 3 red, the same line.
  - With the client hearing the press first: 0 of 42 under the same load and 0 of 4 with the late press.
  - The first job (gh-51853650420) had shown nothing: its delay came after the press had already gone out.
  - Repaired in fc1f091d5, for a drag, a move and a resize alike; the whole desktop run is on its way on that commit. The compositor's own code is unchanged.
- 2026-12-25T22:34Z On main in b7b9d52fb; kit run 51849175120 and desktop run 51856039379, read job by job.
  - Left: a bookmark dragged out of a real browser's menu (item 3), at the system image's next pin.
- 2026-12-25T23:52Z Tried by OS on a real machine with a real browser, in an image with the nineteenth build: a bookmark dragged out of an open folder menu starts, its label follows the pointer to the desktop and over another window, and after the drop nothing is stuck.
  - The menu goes as soon as the pointer leaves it, before the drop. Whether that is the browser's doing or ours was not looked into; it is no fault for a person.
- 2026-12-25T23:52Z checked: Tried once with a real browser: a bookmark dragged out of its menu
- 2026-12-25T23:52Z done

## Result

On main since the nineteenth build (b7b9d52fb): a drag begun by a press inside an open menu starts, and one asked for with a press that is over, or with another app's, is refused and told so. Seen with a real browser on a real machine.
