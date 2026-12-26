---
id: T1553
title: Menus: a press that closes one never reaches the control under it, even in a slow app
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T14:14Z
parent: T535
---

## Goal

An open menu takes the next press beside it: the press closes the menu and does nothing else. In a slow app that can go wrong. The menu closes, and the button that was under it is pressed too.

Found with T1543 by a trace (hosted job gh-51792390746). The framework keeps a press back while the app still has an event to answer. The menu is closed at once, by another way. When the press is let through, the menu is gone and so is what caught presses beside it.

T1543 repairs its own part: its menus sent the app an event as they opened, which no longer happens. The general case stays. Any event that is still unanswered at that moment is enough, for example in a list that was just scrolled.

It was seen with menus in a surface of their own, which are off by default for windows. The menus of the menu bar are always of that kind. Whether a menu inside its window has it too is not known yet.

Menus cannot leave their window by default (T535) before this is repaired.

## Done when

- [x] Shown first, on main: with an app that takes 200 ms to answer an event, a press beside an open menu and what it reaches; with the menu in its window, in a surface of its own, and from the menu bar
- [x] A press that closes a menu, a select's list or another modal popup reaches no control of the window, however long the app takes
- [x] A press made after the menu has closed is not lost
- [x] The check is red on the code before the repair, and the whole kit run is read

## Log

- 2026-12-25T14:35Z assigned: t1543-long-menus
- 2026-12-25T14:35Z Handed to the agent of T1543, whose menus make it likelier. The coordinator's rule: a press is judged as it arrives. If a menu has the window at that moment, the press and its release are the menu's, whatever is on screen when the held input goes on. First it is shown on main, with a slow app, in the three places.
- 2026-12-25T14:35Z started
- 2026-12-25T14:37Z Step 1: check test/slow_press.py (6a2e03474) run on origin/main and on the branch, in window, own surface and shell bar: gh-51800890157.
- 2026-12-25T14:45Z The rule is narrower, on the agent's point: only the press that itself closes the menu is the menu's. One made after Escape or after an item was chosen, while the menu is still leaving, is an ordinary press and lands on what is there after the answer, as today.
- 2026-12-25T15:09Z Step 1 (gh-51803141584): red on main only for a window's menu in a surface of its own with a key unanswered (button pressed in 7 of 10 tries); green in window and shell bar. Plan sent to kit-coordinator: the renderer's popup layer consumes, on the parent window, the press that itself dismisses a grabbed popup.
- 2026-12-25T15:11Z Shown on main by the agent and read by the coordinator (hosted job gh-51803141584): only a window's menu in a surface of its own has the fault, and only with an event the app has not answered yet. There the button was pressed in 3 and 4 of 5 tries. A menu inside its window and one of the menu bar passed every try, and so did a press made after the menu had closed.
  - So it does not happen on the desktop as it is today: windows' menus leave their window only behind a switch (T535).
  - The likely cause: the same press closes the menu in two ways, and the quicker one takes away what catches the press. The coordinator asked for the quicker one to go, in place of a change to the renderer.
- 2026-12-25T15:13Z Built (af2a9db6d): a menu's own popup no longer closes on the popup host's outside click (Wayland); the window's catcher closes it, in the press's turn. main merged (64cb31eaf). Running gh-51805275311 and gh-51805285671.
- 2026-12-25T15:13Z The coordinator read the repair (af2a9db6d). It is in the framework alone: on Wayland a menu's surface is no longer closed the moment a press arrives. What lies over the window closes it, when the press has its turn, as with a menu inside its window.
  - Two differences from what was asked, both right. A menu held open from its trigger is covered too, and a press of any button closes the menu as it goes down, as before.
  - An overlay that is not modal is no longer closed by a press in its own window, as it is inside the window. None of our components opens one that way today.
  - Not proven yet: hosted jobs gh-51805275311 (all the cases) and gh-51805285671 (thirty repeats) are running.
- 2026-12-25T15:14Z Baseline before the repair (gh-51800588187, 5aceafaee, the check cut after outside): os.surface.outside red 19 of 80.
- 2026-12-25T15:14Z The baseline before the repair, read by the coordinator (hosted job gh-51800588187, the long menus with their scroll repair, traces on): the press reached the button in 19 of 80 repeats. So the thirty repeats that are running are enough to show a difference.
- 2026-12-25T15:44Z Outside thirty on the repair (gh-51805285671, 64cb31eaf): os.surface.outside and the rest of overlay-surfaces green 30 of 30; before the repair 19 of 80 red (gh-51800588187).
- 2026-12-25T15:44Z Thirty repeats with the repair, read by the coordinator (hosted job gh-51805285671, 64cb31eaf): 30 of 30, all 65 checks of that file green each time.
  - Without traces the fault showed only once in thirty before, so these repeats alone would prove little. The slow app is the proof: the case that was red on main in most tries is green in every one (gh-51805275311).
  - Left: the slow-app check once more on main and on the branch, with a tenth of a second between Escape and the press, and then the whole kit run.
- 2026-12-25T15:58Z slow_press with the key a moment before the press (e20d9995d; gh-51808805872): on main red 10 of 10 tries in surface-key, the other 23 checks green; on the branch 24 of 24, two runs.
- 2026-12-25T16:57Z checked: Shown first, on main: with an app that takes 200 ms to answer an event, a press beside an open menu and what it reaches; with the menu in its window, in a surface of its own, and from the menu bar
- 2026-12-25T16:57Z checked: A press that closes a menu, a select's list or another modal popup reaches no control of the window, however long the app takes
- 2026-12-25T16:57Z checked: A press made after the menu has closed is not lost
- 2026-12-25T16:57Z Slow-app check red on main and green on the branch (gh-51808805872); items 1 to 3 checked, on Wayland only (macOS and X11 paths not run). Whole kit run 51817894442 on 9de5e67c7 is under way.
- 2026-12-25T18:37Z assigned: kit-coordinator
- 2026-12-25T18:37Z Built and proven; it waits for the whole run of the branch it shares with T1543 (51828046857), and lands with it. The coordinator holds it until then.
- 2026-12-25T19:04Z checked: The check is red on the code before the repair, and the whole kit run is read
- 2026-12-25T19:04Z The whole kit run of the branch it shares with T1543 is read (51828046857 on 30b150b4f): green on arm64, x86_64 and both macOS jobs, nothing of main's list missing. Red on the code before the repair: gh-51808805872, 10 of 10. It lands with T1543.
- 2026-12-26T06:12Z Seen once on main without a slow app: `os.surface.outside` red on x86_64 in run 51902852378 (the menu closed, and the button under the press was pressed), for the first time in the 493 logs kept. It fits this fault, whose repair is on the branch that waits with T1543; not shown by a trace of that run.
  - Only a window's menu in a surface of its own has it, which is off by default.
- 2026-12-26T10:21Z The repair and its check (6a2e03474, 73e0e701b, af2a9db6d) go with kit/t1584-lost-key, cherry-picked there and made a part (slow-press), by the coordinator's word: T1584's repair makes this fault show in most runs without it.
- 2026-12-26T11:06Z slow-press.surface-escape.passed fails in about 7 of 100 tries on kit/t1584-lost-key, with or without T1584's focus line (gh-51937440662; first seen in kit run 51934794822): the press right after Escape to a busy app is swallowed. Never the other way round: nothing is pressed that should not be. Likely the popup's key and the window's press being read from two queues; not traced.
- 2026-12-26T14:14Z done

## Result

On main in 49a01ff0a: the press that closes a menu reaches nothing under it, however slow the app is; the whole runs 51953988217 (kit) and 51949990269 (desktop) read job by job.
- One rare exception is known and has its task: a press made right after Escape while the app is busy (T1617).
