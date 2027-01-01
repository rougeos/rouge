---
id: T2989
title: Library: what Terminal's context menu needs, and a download that waits
status: in-progress
owner: t-terminal-menu
area: kit
created: 2027-01-01
updated: 2027-01-01T02:46Z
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

- [ ] A right press that the terminal gives to a program opens no menu around it; with Shift it opens and the program hears nothing; seen red first, on both processors
- [ ] The terminal says whether something is selected, also as it changes
- [ ] A context menu made from commands tells when it opens and closes
- [ ] Tabs say whether a key or a press chose a tab
- [ ] An environment's download that waits for a metered connection is told to the app

## Log

- 2027-01-01T02:46Z started
- 2027-01-01T02:46Z Read the code. A press on the terminal given to a program: the runtime still tells the ContextMenu around it. Plan: the element that takes the press says so in the backend (one general place), and the context event is not sent for it. Press and hold on a terminal opens no menu today in any case: the runtime times no hold on an element that drags.
