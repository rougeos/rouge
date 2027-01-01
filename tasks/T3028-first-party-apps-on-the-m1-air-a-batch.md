---
id: T3028
title: First-party apps on the M1 Air: a batch of checks on real hardware
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T11:17Z
---

## Goal

The owner, 2027-01-01, through the lead coordinator: “We've got tons of arm64 apps to test on real hardware, we cannot be slowing down.”

Our apps have been checked on arm64 in virtual machines, mostly with 4 KiB pages and with no graphics card. The Air has 16 KiB pages, a real graphics card, a battery, radios and a touchpad.

A batch that runs by itself, in an account made for it, in turns that the Mac coordinator gives:

- each app opens, draws and quits
- Terminal with a new environment
- Files with generated files, Notes, and an install in Software
- Settings and Task Manager against what the system says
- apps that were open before sleep

It never touches the account or the files of the person whose computer it is, plays nothing and restarts nothing.

## Done when

- [ ] The batch has run to its end in a virtual machine, and its times are known
- [ ] Every part has run on the Air on image 39, and each result is in the task of its app
- [ ] The same batch runs again with desktop 90

## Log

- 2027-01-01T10:31Z started: The batch is written down, and an agent builds and rehearses it in a virtual machine. Mac has been asked for an account made for tests and for an hour. Nothing has touched the Air.
- 2027-01-01T10:32Z The owner, 2027-01-01, through the lead coordinator: “feel free to install vnc or something on it if you need visual control in addition to ssh.”
  - This batch takes pictures of its own test session over ssh. It needs no VNC, so nothing that listens on the network is added.
  - The person’s own session is still not pictured or used.
- 2027-01-01T10:34Z Agent t3028-air started: uinput driver on the model of os/tests/system-menu-guest.py; the control socket reads windows, lock and screenshots only (it refuses input on a real session).
- 2027-01-01T10:34Z From the source: the test account needs --admin, since Developer Mode is refused to a non-administrator.
- 2027-01-01T10:34Z How it runs on the Air, settled with Mac:
  - An account made for tests is the only one signed in. The person’s account stays closed.
  - It is an administrator for that time, as Developer Mode is refused to others. Mac wipes it right after.
  - Keys and pointer come from virtual devices. Before each press the program checks that the test account is in front and not locked, and stops if not.
- 2027-01-01T10:40Z Parts A to G are written on kit/t3028-air; A and B are in a first x86_64 rehearsal (run 53126817212).
- 2027-01-01T11:03Z The coordinator has read the whole program that runs on the Air, and parts A and B may run there in Mac’s turn.
  - Before every press it asks whether the test session is in front and not locked. No answer stops the run.
  - It starts nothing while another account has a session, and removes files only as the test account.
  - Stopped by hand, with another session in front, and with a locked screen, it ended at once and left nothing (53128241290).
  - Parts C to F are still being rehearsed, and read before they run.
- 2027-01-01T11:12Z Turn 1 on the Air has started: parts A and B on image 39, with 16 KiB pages, in the account made for tests.
- 2027-01-01T11:16Z Turn 1 on the Air is over, image 39: 54 of 55 checks passed, in under four minutes, and nothing is left there but the test account.
  - Part A, 34 of 35: all seven apps open, draw on the M1’s GPU, and run without a crash or a warning. Software does not quit with Command-Q (T3035).
  - Part B, 18 of 18: the environment downloads by itself in 15 seconds, and a shell is there 2.3 seconds after one press.
  - The coordinator looked at four of the pictures: sharp and whole. Software says there that some app sources are unavailable; that is being looked into.
- 2027-01-01T11:17Z The sentence in Software is explained: Flathub’s list was still being fetched and came seconds later. Software calls that unavailable. Repair: T3037.
