---
id: T3028
title: First-party apps on the M1 Air: a batch of checks on real hardware
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T20:37Z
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
- 2027-01-01T13:27Z Image 40: head a06efab021 on kit/t3028-air-40; B, C, D (run 53140913063) and the sleep halves (run 53143698130) rehearsed as expected; a last run of all parts and the sleep at the head is on.
- 2027-01-01T13:28Z The sleep part is ready and read by the coordinator: a06efab021. Rehearsed with the screen locked in the middle, 14 of 14 (53143698130).
  - Our program opens Terminal with a running command, Files and Notes, and waits. The Mac coordinator puts the computer to sleep and wakes it. Then ours checks windows, the command, the note, Files, typing, the network and the clock.
  - It opens only the test account’s own lock, and only when that session is in front.
  - It waits for image 40 on the Air.
- 2027-01-01T13:37Z Image 40's run on main is green, 84 jobs. The test PC is being updated to it; its old account is backed up and checked. The batch of tests follows there.
- 2027-01-01T13:38Z Image 40 is whole and checked on main (53133603452). The OS coordinator runs this batch on the test PC now, without the sleep part.
- 2027-01-01T13:46Z Head a06efab021 (kit/t3028-air-40) rehearsed whole on full run 53119802786, x86_64 (run 53145035338): all parts, then the sleep halves in the same account; failures only T3035, T3033 and T2760. Ready for the Air and the test PC.
- 2027-01-01T13:47Z The last rehearsal of everything in one go, the sleep part with it, is green but for the three known faults (53145035338, a06efab021): 99 checks passed, 3 failed as expected (T3035, T3033, T2760), 5 skipped.
  - The three faults are repaired in later images or have their tasks.
  - Only the Air itself can show a real sleep, the network’s return, Wi-Fi, Bluetooth and the battery.
- 2027-01-01T13:48Z The batch on the test PC with image 40: 90 checks pass, 4 fail, 3 are skipped; no crash, and nothing is left behind.
  - Three of the failures are known and repaired in desktop 91 or 92. The fourth is a question: the Sound page shows the output in use and offers no choice of another.
- 2027-01-01T13:48Z Run on the test PC with image 40 by the OS coordinator (x86_64, Nvidia, 2560 x 1440): 90 passed, 4 failed, 3 skipped, no crash, nothing left behind.
  - Three of the four are known (T3035, T3033, T2760). The fourth is the check’s own: it asked for every sound output on the Sound page, which shows the current one; the choice is T2899.
  - First windows: Files, Notes and Software after 0.2 s, Terminal after 0.7 s.
  - Memory 10 s after the start: Notes 72 MB, Terminal 75, Software 146, Settings 147, Files 150, Task Manager 203.
  - Two checks are being corrected, the one of the sound and the press on Open Folder.
- 2027-01-01T13:50Z Image 40 stands on the M1 Air, and the whole batch runs there now, as the test account.
- 2027-01-01T14:03Z Run on the M1 Air with image 40, every part and a real deep sleep: 112 checks passed, 4 failed, 2 skipped, no crash, nothing left but the test account. Pictures looked at by the coordinator.
  - Three of the four are known: Software’s Quit by keys (T3035) and Files’ windows after Quit (T3033), both in image 41, and Return on Open Folder (T2760, T3048).
  - The fourth is open: once, Task Manager’s Force Quit brought no question, on Notes that had just started. The part is repeated with pictures.
  - After the sleep, 13 of 13: clock, network, the running command, the note, the windows with their sizes and places, Files, and typing. The sleep was started directly, so this says nothing about the lock after a wake.
  - The press on Open Folder missed: the card of an empty folder is shorter than the batch reckons.
  - Developer Mode’s download: 0.9 GB in 16 s, started with no app open.
- 2027-01-01T14:07Z Second turn on the M1 Air, image 40: a sleep made by the login service, as the menu makes it. The screen was locked after the wake, the account’s password opened it, and 14 of 14 checks passed after it.
  - Force Quit in Task Manager brought no question again, at the same step: 2 of 2 on the Air, never in a virtual machine or on the test PC. Being looked into under T2895.
- 2027-01-01T14:22Z Part f with Force Quit's story is green (head 0d328a2c27, run 53149437049), sent for the Air; the --sleep-by login check is in rehearsal.
- 2027-01-01T14:26Z Third turn on the M1 Air, image 40, Task Manager alone: the missing question is explained. An app picked in its first 2 to 3 seconds does not stay picked. 10 of 10 later tries asked, and Force Quit ends the app.
- 2027-01-01T14:49Z Head 26e8ad3723 rehearsed (run 53151753693): part f and the sleep halves with --sleep-by login pass; the dropped selection is named as T3067. The batch's work is done until the Air runs again.
- 2027-01-01T14:50Z The batch’s last head for now, 26e8ad3723, rehearsed for the parts that changed (53151753693). Next on the Air with image 41, then with the first image that has desktop 93.
- 2027-01-01T16:17Z Part h written on kit/t3028-air-42 (a079317d07; 26e8ad3723 untouched): Preview, Cosmos, ten quick picks, Developer Mode off and on again; part f presses Notes' row and judges by what is selected (T3075). Rehearsal gh-53164657494 on the x86_64 TEST image of run 53138396869 (image 41's content).
- 2027-01-01T17:01Z M1 Air, image 41 (26e8ad3723), all parts with a sleep by the login service: 120 passed, 1 failed, 1 left out.
  - Failed: Return on Open Folder in the dock, known, repaired in desktop 92.
  - Left out: an editor linked and running there, as it needs a large download.
  - Right since 41: Software quits by its key, and Files’ windows come back after Quit.
  - After the wake the screen was locked, the password opened it, and 15 of 15 were as before. No crash and no failed unit.
- 2027-01-01T17:23Z For a part after Preview and Cosmos: an editor for arm64 (Zed or Cursor, from Software), linked to an environment on the M1 Air, its terminal and a file saved. The OS coordinator asks for it; the large download was the only reason it was left out.
- 2027-01-01T17:25Z Test PC, image 41 (26e8ad3723), run by the OS coordinator: 95 passed, 1 failed, 2 left out, no crash. The one failure is the same as on the M1 Air: Return on Open Folder, repaired in desktop 92. So image 41 is checked on both real machines.
- 2027-01-01T17:28Z Part h is rehearsed green on image 42's x86_64 TEST image (run 53171203405, head ee23f1695d): h 44 pass in 275 s, c 13 pass, f 9 pass. The whole batch and the sleep halves are being rehearsed on the same code for the other parts.
- 2027-01-01T17:54Z The batch for image 42 is ready: kit/t3028-air-42, 84fc89a54d, with a part for Preview, Cosmos, Task Manager and turning Developer Mode off. Its rehearsal in a virtual machine passed but for the known T3067 and two lines of its own about Software’s page, which are repaired and being rehearsed again (53173267963, 53176395303).
- 2027-01-01T18:15Z Put right: the two failures about Software’s page in the rehearsal came from the batch, which pressed a tile of the front page before the search’s list had replaced it. It waits for the list now (c0b85b339a) and that part is being rehearsed again (53178997602).
- 2027-01-01T18:51Z Head for the Air on image 42: kit/t3028-air-42, 86c25d6544.
  - Rehearsed on image 42's x86_64 TEST image: whole batch and sleep halves (gh-53173267963), h 44 of 44, part d 10 of 10 after its search race was fixed (gh-53181268881).
  - Seen once in the VM: Task Manager's silent drop (T3067, known until desktop 93).
- 2027-01-01T18:51Z The batch for image 42 is rehearsed and ready: kit/t3028-air-42, 86c25d6544. In a virtual machine every part passed, the new one with 44 of 44. Open: once the catalog did not show an app within 90 seconds, cause not known; the check keeps what Software shows if it happens again.
- 2027-01-01T19:12Z Image 42 on the M1 Air: started at 19:06 UTC and stopped after two minutes, because somebody was using the laptop by hand in the same account. Not a result. It starts again once the laptop is free.
- 2027-01-01T19:31Z M1 Air, image 42, every part with a real sleep in the middle (86c25d6544): 169 passed, 1 failed, 1 left out. No crash. The failure is the known T3067, repaired in desktop 93.
  - New on real hardware: Preview with pictures and PDFs, Cosmos with a public page and a wrong address, Developer Mode off and on again.
  - Next: a real install from Flatport (Blender), and an editor linked to an environment on arm64.
- 2027-01-01T19:43Z Image 42 on the test PC: the whole batch passed, 144 checks of 144.
- 2027-01-01T19:44Z Test PC, image 42, run by the OS coordinator: 144 of 144, every part but the sleep. So image 42 is checked on both machines.
- 2027-01-01T20:37Z Image 44 lets several people be signed in at once. The batch does not unlock through the compositor's socket, so that change does not touch it. It stops when anybody else has a desktop running, and that stays: before a batch on 44 the other person is signed out. Asked of OS: whether a desktop that the batch starts itself begins locked.
