---
id: T1560
title: Menus: one closed right after it opened loses its blur as it fades
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T06:32Z
parent: T535
---

## Goal

A menu that leaves its window has the desktop's blur behind it (T1529). When it closes, the compositor keeps a picture of it and fades that. Closed right after it opened, the picture is made without the blur: what lies behind the menu jumps sharp for the time of the fade, a quarter of a second.

Found on 2026-12-25 while T1543's checks were read. It is on main: 20 of 40 tries at twice the scale (hosted job gh-51826979177), and none of 40 with 0.3 seconds between the menu's first picture and Escape. T1543's branch has it as often.

The check of T1529 did not show it. It held an older menu's picture on the screen by mistake, and what it read was decided by that.

What is known of the cause: the compositor finds that the blur it last drew does not fit the menu as it is now (`as_drawn` in `desktop/compositor/src/blur.rs` says no). Which part does not fit is not known yet.

It is seen only where menus are in a surface of their own: today the menu bar's menus have no blur, and a window's menus are there behind a switch. So it is no fault that a person meets on today's image, and it is to be gone before that switch is turned on (T535).

## Done when

- [x] The cause is known from the compositor's own words in a red try, not from reading alone
- [x] A menu closed at any moment after it opened leaves with the blur it was last seen with: at once, in the next frames and later, at scale 1 and 2, on both painters; and a menu opens at the size it keeps
- [x] The check closes a menu at once after its first picture and after a rest; the first was seen red on main
- [x] The compositor's whole check and the framework's are green on the tree that lands

## Log

- 2026-12-25T18:18Z On main and on T1543's branch alike; the compositor's words in every red try: the blur it has does not fit the menu as it is now. Next: which part of it does not fit.
- 2026-12-25T18:18Z started
- 2026-12-25T18:18Z Branch kit/t1560-leaving-blur from main. A hosted trial prints which part of the blur does not fit (no entry, no place, scale, mask or box) in each try.
- 2026-12-25T18:26Z Cause, from the compositor's words (gh-51828107918): the blur was made for the popup at 260 pixels high, and the app had since committed it at 258 (it opens the menu 130 points high and moves it to 129 about 30 ms later). Closed before that commit is drawn, the picture is made from the newer shape and the older blur does not fit. Plan sent to kit-coordinator.
- 2026-12-25T18:26Z The cause, in the compositor's words (gh-51828107918, all 17 red tries): the blur was drawn for a menu 130 points high, and the menu as last told is 129. The app opens it at 130 and corrects that about 30 ms later. Closed before the correction is drawn, the picture mixes the new shape with the old blur, which does not fit, and goes without.
  - The repair, agreed: what leaves takes the shape the last frame drew, so that its blur fits. The compositor alone.
  - The second half of this task: why the app says 130 first. Without the switch nobody sees it; with it, a menu's lower edge moves by a point just after each opening at twice the scale.
- 2026-12-25T18:26Z reworded item 2 of 'Done when'; it was: A menu closed at any moment after it opened leaves with the blur it was last seen with: at once, in the next frames and later, at scale 1 and 2, on both painters
- 2026-12-25T18:28Z Repair written (kit/t1560-leaving-blur, 0b8e9f499): each frame keeps the material parts it drew for popups that asked for an exit; the picture uses those. New case in headless-check.py and an at-once close in popup_blur.py. Red and green: gh-51829284955; the compositor's whole check: a desktop run on the branch. Neither read yet.
- 2026-12-25T18:42Z gh-51829284955 on 0b8e9f499: popup_exit 70 of 70, both new rows red with the repair out on pixman and gles; popup_blur closed at once 40 of 40 and rested 40 of 40 on pixman, 20 and 20 on gles; without the repair closed at once red 6 of 16. The coordinator found the fill still read as committed: repaired with two more rows (55b0c8f2d, to be pushed after the desktop run).
- 2026-12-25T18:42Z The compositor's repair is proven in a hosted job (gh-51829284955), on 0b8e9f499:
  - A menu closed at once after its first picture keeps its blur in 40 of 40 tries, and in 20 of 20 on the graphics painter. With the repair taken out it is lost in 6 of 16.
  - The new case without the framework (a client that commits another shape and closes in the same breath) is green on both painters, and red in all four rows without the repair.
  - Still to come: the branch's desktop run (51829287921), the fill as last drawn (written, not pushed yet), and why a menu opens a point too high.
- 2026-12-25T18:49Z Pushed 55b0c8f2d (the leaving popup's fill is kept from the last frame too); hosted red/green of the new rows is gh-51831720671, desktop run started. 130/129: gh-51831863734 prints the scale the renderer fits at, and tries the fit with the window's scale.
- 2026-12-25T18:53Z 55b0c8f2d, gh-51831720671: popup_exit 74 pass 0 fail on both painters; with the parts and the fill read from the surface again, the four new (undrawn) rows are red on pixman and on gles (8 reds, far 81 to 153). Desktop run 51831714305 in progress.
- 2026-12-25T19:00Z 130/129: gh-51831863734 measured it. The popup host keeps the scale read when the window was made (1), so menus are fitted at scale 1 and moved a point once laid out at 2, in every scale-2 scene, hidden title bar too. Telling the host the window's scale before the fit (public call, no patch) gives 129 at once. Plan sent to kit-coordinator; not written yet.
- 2026-12-25T19:01Z e4622aef8 on kit/t1560-leaving-blur: a window's popup host is told the window's scale where a sync begins; checks fitted.scale-1.5 and 2 (menu, select, submenu), rescaled.menu, shell-menus.fitted. Hosted proof and fault: gh-51833303224.
- 2026-12-25T19:06Z The desktop run on the compositor's half is read (51831714305 on 55b0c8f2d): 6,340 checks a processor type, no failure, the eight new rows among them. It goes onto the next joint tree. The framework's half (a menu opens at the size it keeps) is in its trial.
- 2026-12-25T19:06Z checked: The cause is known from the compositor's own words in a red try, not from reading alone
- 2026-12-25T19:08Z Desktop run 51831714305 on 55b0c8f2d passed: all four parts on arm64 and on x86_64.
- 2026-12-25T19:20Z gh-51834430974: fitted and rescaled 8 pass, 7 red without the call; the scale-1 light leaving checks 80 of 80 over 40 rounds, so their two reds in one earlier run (gh-51833303224: the held picture was not held) are unexplained. Whole part six times: gh-51835591859.
- 2026-12-25T19:32Z gh-51835591859: the whole popup_blur part six times with the compositor's log, 56 of 56 each; the two earlier reds did not come back (one run in all, unexplained).
- 2026-12-25T19:51Z The framework's half is accepted (e4622aef8, with its checks in aef98a283): a menu opens at the size it keeps, at 1.5 and 2 times the scale too.
  - Proven in two hosted jobs (gh-51833303224, gh-51834430974); with the repair taken out its checks fail. The whole blur part then passed six times out of six (gh-51835591859).
  - In the first of these jobs two older lines failed once, a menu closed at once and one closed at rest, at scale 1. They did not come back in 40 rounds, nor in the six whole parts.
  - One of the two is the check's: it read before the menu had closed. The other is open: a menu went without its fading picture and the compositor did not say why. It now counts each way that can happen, and the part runs ten times on a busy machine (gh-51837247192).
- 2026-12-25T19:52Z gh-51837247192, ten whole parts on a loaded machine: no red in the leaving checks. wire.told-first red in two (a popup destroyed before its first buffer counts as not told; the check's rule is main's). popup_exit again: gh-51839349429.
- 2026-12-25T19:52Z The whole blur part ran ten times on a machine kept busy (hosted job gh-51837247192): a menu closed at once or after a rest left with its blur every time. The failure seen once did not come back, so its cause is not known; the compositor now counts each menu that goes without its fade and says why (8bdb4d57c), and that stays.
  - Another line of the same part failed in two of the ten: it takes a menu that was closed before its first picture for one that was told too late. The line is the check's to repair, nothing is wrong on the screen.
  - The step popup_exit did not run in that job (a wrong folder); it runs again with the new counts.
- 2026-12-25T19:58Z 5c2e3860f: a popup gone before its first buffer is not judged by wire.told-first. gh-51839415532, wire ten times under load: 6 of 6 each. Whether such a popup appeared in those ten is not visible (the check's output is cut).
- 2026-12-25T19:59Z The check that took a menu closed before its first picture for one told too late is repaired (5c2e3860f): only menus that had a picture are judged, and six of them are asked for. Ten runs on a busy machine passed (gh-51839415532); none of them had such a menu, so the new rule was not used there. The step popup_exit passed with the new counts, 74 of 74 (gh-51839349429). What is left is the whole run on the joint tree.
- 2026-12-25T20:10Z gh-51839349429: popup_exit on both painters 74 of 74 at 8bdb4d57c. Nothing more from the agent; T1560 waits for the joint tree.
- 2026-12-25T21:16Z On the desktop's next joint tree (kit/joint-t, 476557362: main, T1560, the check repairs of T1512 and T423, T1555 and T1551). The whole kit run 51849175120 and the whole desktop run 51849178217 are started on it, both processor types.
- 2026-12-25T21:35Z The joint tree's desktop run 51849178217, read on every part, both processor types: 6,588 checks passed and 2 failed on each. Both are older lines of T1484 that expected an app to hear nothing when its drag is refused; since T1551 it is told at once.
  - The check now tells the two apart: a refusal is told as the drag is asked for, a drag that began only when it is dropped (5c3cd5afc). The whole desktop run starts again on that tree; the kit run goes on, as nothing of it changed.
- 2026-12-25T21:59Z The whole kit run 51849175120 on the joint tree is read: every job green on both processor types and on both macOS versions, 5,851 check names, none of main's 5,839 missing, no stage that waited. The new ones are this task's (closed at once, fitted at scale 1.5 and 2, the scale changed with a menu open).
  - The desktop's own checks of it are green in run 51851433848 on both processor types. That run has one red line, of another piece (T1551), so nothing has landed yet.
- 2026-12-25T22:34Z checked: A menu closed at any moment after it opened leaves with the blur it was last seen with: at once, in the next frames and later, at scale 1 and 2, on both painters; and a menu opens at the size it keeps
- 2026-12-25T22:34Z checked: The check closes a menu at once after its first picture and after a rest; the first was seen red on main
- 2026-12-25T22:34Z checked: The compositor's whole check and the framework's are green on the tree that lands
- 2026-12-25T22:34Z assigned: kit-coordinator
- 2026-12-25T22:34Z done
- 2026-12-26T06:32Z The red round that was never explained is a different fault, it seems, from the one seen now: in run 51906760403 (arm64) `leaving-at-once` was red because the Escape never closed the menu, so no popup left at all. The compositor's counts, added here, show it. Filed as T1584.

## Result

On main in 24b08e1eb: a menu closed right after it opened keeps its blur as it leaves; kit run 51849175120 and desktop run 51856039379, read job by job.
The cause: a menu that went before its newest picture was drawn left with that picture's shape and the last frame's blur, and at a scale over 1 it was moved a point once it had been drawn. It leaves with what the last frame showed now, and is told its window's scale before it is fitted.
One red round of a trial was never explained and never came back; the compositor counts how each menu leaves, so that a next one says more.
