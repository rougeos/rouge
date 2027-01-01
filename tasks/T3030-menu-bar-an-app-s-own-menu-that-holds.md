---
id: T3030
title: Menu bar: an app's own menu that holds only Quit is not shown beside the app's name
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T16:33Z
parent: T2981
---

## Goal

Seen on image 39, installed: “Notes Notes File” and “Terminal Terminal File Edit”. The first name is the desktop’s, with its own menu (T2537). The second is a menu of the app that holds only role("quit").

Notes, Terminal, Settings and Task Manager have such a menu. They can’t just take it out: an app with a window answers Command-Q only where its menus have the role (registry.ts, resolveHandlers).

Proposal: on our desktop, a menu whose only item is role("quit") is not published as a title. The role stays in the registry, so Command-Q goes on working. It is decided by what is in the menu and not by its name, as an app’s name is only a claim. On macOS nothing changes.

To decide with it: where an app’s own items of that kind go, such as About or Settings. On a Mac they stand under the app’s name.

One question: Files and Preview have no such menu. Does Command-Q quit them on our desktop?

## Done when

- [x] The bar shows the app’s name once for the four apps
- [x] Command-Q and Quit under the name quit an app of each kind, with and without such a menu
- [x] A check reads the bar of an app in a sandbox

## Log

- 2027-01-01T10:40Z Apps' proposal is taken, for build 91: a menu that holds only Quit is not published as a title, judged by what is in it. Command-Q goes on working. Whether it quits Files and Preview is looked at first, with real keys.
  - Where About and Settings of an app go stays open: no app of ours has them yet.
- 2027-01-01T10:40Z started
- 2027-01-01T10:46Z Before the change, by reading the code (the real-key run follows):
  - Command-Q quit Notes, Terminal, Settings, Task Manager (their menus have the role) and Cosmos (its own handler).
  - Files: it closed the windows and the app stayed (it runs without one, T2754).
  - Preview: nothing. Its table names the key, no menu has the role and nothing handles it.
  - Software and any app with no commands: nothing.
  - Doing: a Quit-only menu is left out of what goes to the bar; Command-Q asks an ordinary window's app to quit on our desktop.
- 2027-01-01T10:46Z Code and checks pushed: kit/t3030-name-once d91f6f873c. Node tests of commands and react pass on the Mac. Next: hosted jobs on both processors, and the same checks on the old code to see them red.
- 2027-01-01T10:47Z Hosted jobs running: new code and old code, arm64 53127568170 / 53127578527, x86_64 53127591085 / 53127604202; the branch's kit run 53127529049.
- 2027-01-01T10:58Z Node and Rust checks seen red on the old code, on both processors (53127578527, 53127604202), and green on the new (53127568170, 53127591085). Those jobs had no compositor, so the screen checks were not judged there.
  - The first kit run found that the new code read a variable the framework's interface does not list. Now a piece of the desktop is known by its shell surfaces instead: 95ab60bedf.
  - Running: kit run 53128746795, both processors.
- 2027-01-01T11:13Z Screen checks seen red on the old code, real keys under our compositor, arm64 (53129771933): Command-Q did not quit an app with no Quit in its menus, nor one with no commands; a Quit-only menu was a title of the bar, also read from a sandbox.
- 2027-01-01T11:38Z Kit run 53128746795 (arm64): two old checks met the new Command-Q, both as meant: a key check pressed Command-Q expecting nothing, and a web page check expected the page to get it in an app that says nothing of Quit. Both changed (9579ed4523). Everything else passed, the new screen checks among them.
  - Running: kit run 53133031451 with the x86_64 jobs.
- 2027-01-01T11:55Z Read whole by the coordinator, accepted and joined into desktop 91 (a625ad0d43). Left: 91's whole runs on both processors.
- 2027-01-01T12:24Z Kit run 53133031451: every arm64 job that has ended is green (the last, behaviour-1, is still going), macOS too; the x86_64 tests are running.
- 2027-01-01T12:56Z Kit run 53133031451 at 9579ed4523 (with x86_64) is green: every arm64 and x86_64 job and macOS; no FAIL. The new checks pass on both (quit-key.*, exported.boxed.quit-alone on arm64, web-keys, command_key).
  - UNJUDGED lines are not of this change.
  - Screen checks were seen red on old code on arm64 only (run 53129771933).
  - Nothing tried on an installed image. Ready for review; not landed.
- 2027-01-01T13:10Z checked: A check reads the bar of an app in a sandbox
- 2027-01-01T13:10Z On main with desktop 91 (761176395b). Left: seen once on an installed system, with image 41
- 2027-01-01T14:50Z On main since desktop 91. Nobody works on it now: it waits for image 41, to be seen once there, and is then closed
- 2027-01-01T14:50Z assigned: kit-coordinator
- 2027-01-01T16:01Z Seen on image 41, x86_64 hosted (runs 53157634097, 53159741722): Notes, Terminal, Settings, Task Manager, Files, Software and Preview have their name once in the bar, and Quit under it quits each. Control-Q quits all but Terminal, which quits by Control-Shift-Q by its own table (Control-Q stays the shell's, also on the list of sessions).
- 2027-01-01T16:33Z checked: The bar shows the app’s name once for the four apps
- 2027-01-01T16:33Z checked: Command-Q and Quit under the name quit an app of each kind, with and without such a menu
- 2027-01-01T16:33Z done

## Result

Seen on image 41: one name in the bar, and Quit works for Notes, Settings, Task Manager, Terminal and an app with menus of its own. Terminal quits with Control-Shift-Q, as Control-Q belongs to the shell in it.
