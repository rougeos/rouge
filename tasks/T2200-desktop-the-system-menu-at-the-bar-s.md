---
id: T2200
title: Desktop: the system menu at the bar's start
status: in-progress
owner: t2200-system-menu
area: kit
created: 2026-12-27
updated: 2026-12-27T21:42Z
---

## Goal

The owner, 2026-12-22, on the menu bar (T430): "We'll need an equivalent of the Apple menu all the way to the left."

The mark for it is in the bar since then and opens nothing. So today nobody can restart, shut down, sleep or sign out from the desktop.

What it stands on is on `main`: a menu that opens out of the menu bar (T879), and the base's one call to sign out, restart and shut down (T878, `os/services/leave`).

What the menu holds was asked in T430 and is still open (D210, "Still open"). It is asked in one design round, with real rows:
- the menu itself;
- the question before a session ends, when an app has unfinished work or another person is signed in (T933, D422);
- the key that opens the first menu from anywhere (T1790).

A row that does nothing yet is not drawn.

## Done when

- [ ] The desktop's program can sign out, restart, shut down, sleep and lock, each by one call of ours, with a stand-in for the checks; every answer of the base's service has its own case
- [ ] The owner has said yes to what the menu holds, to the question before a session ends (T933) and to the key that opens it (T1790)
- [ ] On an image: each row of the menu does what it says, by the pointer and by the keyboard alone, and a screen reader hears each by its name

## Log

- 2026-12-27T21:25Z assigned: t2200-system-menu
- 2026-12-27T21:27Z started
- 2026-12-27T21:27Z Read the brief, the three tasks, the leave service's page and the code around the bar. Writing the plan for the coordinator.
- 2026-12-27T21:27Z Plan sent to the coordinator. Found: no Settings or Task Manager window exists yet, so the menu draws no row for them; the compositor does not yet lock before a sleep.
- 2026-12-27T21:28Z Plan accepted by the coordinator, with changes. Step 1 begins, step 2 beside it.
  - Sleep is a request of the system helper's to the login service, not a started program. It locks first, and sleeps after 3 s even if the lock has not said so.
  - The unfinished-work list is read by the helper; an app is told by its process.
  - Two findings:
  - No Settings, Task Manager or Software window exists on main yet, so a built menu draws no row for them.
  - Today nothing asks an app to close politely before the session ends: an app that cannot say it has unsaved work (a sandboxed or foreign one) is ended with SIGTERM. Step 2 draws the answer: ask its windows to close first.
  - The compositor does not yet lock before a sleep (a lid closed wakes unlocked). That is a piece of its own, which the coordinator starts.
- 2026-12-27T21:36Z Step 1 is written on kit/t2200-leave (5dbf7d619): the calls that end a session, sleep (locked first), the order to lock, and the unfinished-work list read by the helper.
  - Local: the node tests pass; 7 faults put back, each caught.
  - Hosted job gh-52175071129 runs the Rust, the helper's checks, the types and 6 faults in the helper.
- 2026-12-27T21:42Z Step 2 is drawn on kit/t2200-menu: the menu, the question and the wait, over a desktop with two windows.
  - Pictures come from a hosted job (gh-52175500421), looked at in light and dark; the wording was then made plainer.
  - No checks for the look before the owner's yes.
