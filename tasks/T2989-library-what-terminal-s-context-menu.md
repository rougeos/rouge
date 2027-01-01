---
id: T2989
title: Library: what Terminal's context menu needs, and a download that waits
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T05:42Z
parent: T507
---

## Goal

Terminal gets a menu on a right press over the shell, with Copy, Paste, Select All and Clear History. Four small things in the library are missing for it. Asked for by the apps coordinator, 2027-01-01.

**What blocks it:** a program that asked for the mouse (vim, or tmux with the mouse on) gets the right press, and the menu around the terminal opens as well. A press that the terminal gives to the program must open no menu. With Shift it opens the menu and the program hears nothing, as today.

**Smaller, none of them blocks:**

- The terminal says whether something is selected, so that Copy can be off.
- A context menu made from commands tells the app when it opens and closes.
- Tabs say whether an arrow key or a press chose a tab. Terminal puts the keyboard into the shell after a choice, so each arrow key leaves the row after one step.

Beside them, for the environments (T2986): the library tells an app that a download waits for a connection that is not metered.

## Done when

- [x] A right press that the terminal gives to a program opens no menu around it; with Shift it opens and the program hears nothing; seen red first, on both processors
- [x] The terminal says whether something is selected, also as it changes
- [x] A context menu made from commands tells when it opens and closes
- [x] Tabs say whether a key or a press chose a tab
- [x] An environment's download that waits for a metered connection is told to the app

## Log

- 2027-01-01T02:46Z started
- 2027-01-01T02:46Z Read the code. A press on the terminal given to a program: the runtime still tells the ContextMenu around it. Plan: the element that takes the press says so in the backend (one general place), and the context event is not sent for it. Press and hold on a terminal opens no menu today in any case: the runtime times no hold on an element that drags.
- 2027-01-01T02:56Z Commit 6821d06ce3 on kit/terminal-menu: all five written. Type check and component, system, react and command tests pass; notices pass. Native checks running on the build machine; hosted jobs after 04:00Z.
- 2027-01-01T03:30Z All five written on kit/terminal-menu at 81aa7caa64. Build machine (arm64): terminal-menu passes with the stand-in engine and with the real one, the terminal's view tests 17 of 17; tabs, terminal-tabs and terminal-size passed at 0d6d2f9474.
  - Found by the stand-in run and fixed: whether a press reached the program was decided at release, so an answer arriving in between opened the menu.
  - Next: hosted arm64 and x86_64 with faults put in, after 04:00Z.
- 2027-01-01T04:23Z Hosted runs at 81aa7caa64, arm64 (gh-53085572203) and x86_64 (gh-53085583436), the same on both: as pushed, terminal-menu, terminal-tabs, terminal-size and tabs pass with the real engine, terminal-menu also with the stand-in, the terminal's view tests 17 of 17.
  - With faults put in, .handed, .over, .selected, .arrow and the view test fail; with onOpenChange not passed on, .plain fails.
  - Ready for the coordinator's review.
- 2027-01-01T04:23Z checked: A right press that the terminal gives to a program opens no menu around it; with Shift it opens and the program hears nothing; seen red first, on both processors
- 2027-01-01T04:23Z checked: The terminal says whether something is selected, also as it changes
- 2027-01-01T04:23Z checked: A context menu made from commands tells when it opens and closes
- 2027-01-01T04:23Z checked: Tabs say whether a key or a press chose a tab
- 2027-01-01T04:23Z checked: An environment's download that waits for a metered connection is told to the app
- 2027-01-01T04:26Z Coordinator: read and joined into the 89th desktop build, with one small repair: a press that was taken is forgotten as the next one goes down. Apps' menu over the shell (T507) is in the same build. The whole run on both processors is going.
- 2027-01-01T04:26Z assigned: kit-coordinator
- 2027-01-01T04:45Z Apps found two things. What onOpenChange returned was taken for a cleanup: repaired on kit/joint-89b, with the same in the menu list. An arrow key is known by where it sits, so one made up by a program such as wtype counts as a press: written down, not changed.
- 2027-01-01T05:42Z done

## Result

On main in the 89th desktop build (6623fe4240). A right press that a program got opens no menu over the terminal, the terminal says whether something is selected, tabs say what chose them, and a download that waits for a connection that is not metered is told. Left as it is: press and hold opens no menu on a terminal. Not checked on macOS or with a screen reader.
