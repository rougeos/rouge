---
id: T2200
title: Desktop: the system menu at the bar's start
status: in-progress
owner: t2200-system-menu
area: kit
created: 2026-12-27
updated: 2026-12-27T22:13Z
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
- 2026-12-27T21:49Z Step 1 is ready for review: kit/t2200-leave at a9cbe015e.
  - Hosted job gh-52175071129: 350 node tests, the types, the Rust tests and the session checks pass; five of six helper faults caught.
  - The sixth, another account's work counted, was not: a check was added, and gh-52176191296 shows it red with the fault and all green without.
  - Step 2 is drawn on kit/t2200-menu at 8c6ff3d92 and waits for the coordinator's look.
- 2026-12-27T21:49Z Found on the way (T2213): the image builds the framework's module without the part that lets a menu open out of the menu bar. The base's coordinator is asked to switch it on; the menu's look on an image waits for that build.
- 2026-12-27T21:58Z Looked at the drawing's 24 pictures. The menu, the waiting item in the bar and the cover stand.
  - Sent back before the owner's round: with someone else signed in the question asks for an administrator's password, as D422 says; apps with their own icons; titles that say what is so where nothing can be answered; what "Finish First" does in words.
- 2026-12-27T21:59Z Step 1 read whole and accepted, with one repair: an app's own weak hold does not stop its person's sleep, so it must not be named as the cause.
  - The base is asked two things before the closing of windows is built: a call that says whether it would, and how long an administrator's yes may wait.
- 2026-12-27T22:01Z Agreed with the base how an end of the session goes: it is prepared first, on a connection that stays open, so that every refusal is said before a window has closed; closing the connection cancels it; ten minutes at most.
- 2026-12-27T22:11Z Design round redrawn after the coordinator's look: kit/t2200-menu at f698e6ba5, pictures of every state in light and dark from hosted job gh-52178627073. Sent to the coordinator for a look before the owner sees it. The check of the dialog with one button is still running.
- 2026-12-27T22:13Z Check of the dialog with one button (hosted job gh-52178736959, f698e6ba5): 0 failures clean; with Escape unwired, the Escape check fails and no other. The Return and no-Cancel checks have not been seen to fail.
