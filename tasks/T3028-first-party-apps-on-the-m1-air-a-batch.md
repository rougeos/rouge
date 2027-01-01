---
id: T3028
title: First-party apps on the M1 Air: a batch of checks on real hardware
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:51Z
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
- 2027-01-01T11:36Z Command-key rehearsal of all parts (run 53129667693): the three stop cases passed. Open: Software ignores Quit by keys; a reopened Files shows one window of two (to be repeated with two folders).
- 2027-01-01T11:36Z All parts ran in a virtual machine with Command as the shortcut key, and the three stop cases passed again (53129667693).
  - Both faults of the product it found are known and repaired for desktop 91: Command-Q in Software (T3035), and Files’ windows lost at Quit (T3033).
  - Three faults were the script’s own. They are repaired and in rehearsal. The second turn on the Air follows when that has passed and has been read.
- 2027-01-01T11:56Z Head e6d1100169 sent for C to F (G not ready). Rehearsal of f5f730a5b6 (run 53132875174): F and E pass, B passes, C and D with the failures known or traced to the script; e6d1100169 in rehearsal (run 53134963183).
- 2027-01-01T11:56Z Parts C to F are read by the coordinator at e6d1100169 and may run on the Air when their last rehearsal has passed (53134963183). They touch only what the test account made itself. The part around a sleep follows on image 40.
- 2027-01-01T11:58Z The batch also runs on the physical x86_64 test PC, on image 40. The OS coordinator prepares the account, reads the program and starts it. A version for the new folders of image 40 is being made, with a page that says how to run and stop it.
- 2027-01-01T12:06Z C and D passed on e6d1100169 (run 53134963183). Next: one commit for image 40 on kit/t3028-air-40.
- 2027-01-01T12:07Z Turn 2 on the Air has started: parts F, C, D and E on image 39, at e6d1100169, which passed its rehearsal (53134963183).
- 2027-01-01T12:08Z Image 40 head f02ee962cc on kit/t3028-air-40 (paths, Back, SKIPs, trials/air/README.md); rehearsing on run 53119802786 as 53136253708 (Control key, stops) and 53136257090 (Command key, G).
- 2027-01-01T12:12Z Turn 2 on the Air is over, image 39: 34 checks passed, 1 failed as known, 2 skipped, in under five minutes. Nothing is left but the test account.
  - Right on the real computer: Task Manager’s figures, Quit and Force Quit; the Trash and Undo, byte for byte; Notes; installing, opening and removing an app; battery, Wi-Fi, Bluetooth and sound in Settings.
  - Known: Files’ windows after Quit (T3033), repaired in desktop 91.
  - New: Return on Open Folder in the dock’s card does nothing (T3048). The pointer works.
  - Both turns together: 88 passed, 2 failed, both repaired in desktop 91. The part around a sleep follows on image 40.
- 2027-01-01T12:12Z Both turns on the M1 Air with image 39 are over: 88 checks pass, the 2 that fail are repaired in desktop 91. Next on both computers is image 40.
- 2027-01-01T12:12Z Counted again from both logs: turn 1 passed 55 of 56 checks, turn 2 34 of 35, so 89 of 91 together. The entries before say one too few.
- 2027-01-01T12:49Z Image 40 is clear for the M1 Air: every check in a virtual Mac with its page size passes. The Mac's coordinator puts it on as soon as its signed build is ready; the batch of tests on 40 follows there. On the test PC it waits for main's run.
- 2027-01-01T12:51Z The program for image 40 is read by the coordinator: 822fd3a3ba on kit/t3028-air-40. It touches only what it made itself in the test account, and no line holds the name of a network.
  - Rehearsed on x86_64, image 40: all parts, each at least once (53136253708, 53136257090, 53138504153). The last run with the final repairs is going (53140913063); it goes on the Air after that and after the Mac coordinator’s word.
  - The sleep part follows on its own: our apps open, the Mac coordinator puts the computer to sleep for 8 seconds, then our checks go on.
  - Found in rehearsal: no Install after Remove (T3051, repaired), and a press on a search result that was lost twice (T3063).
- 2027-01-01T12:51Z For image 40: head 822fd3a3ba sent for the Air without G (in rehearsal, run 53140913063); the sleep check that waits for Mac's sleep is on the branch, in rehearsal.
