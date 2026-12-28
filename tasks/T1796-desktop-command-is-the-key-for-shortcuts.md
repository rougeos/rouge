---
id: T1796
title: Desktop: Command is the key for shortcuts, in every app
status: in-progress
owner: t1796-command-key
area: kit
created: 2026-12-26
updated: 2026-12-27T20:22Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Our design says that on our desktop the key for shortcuts is Command, as on a Mac (D63 and the page of the command system). It is not built: an app of ours on the running desktop takes Control for them and writes "Ctrl+C", as on any other Linux.

Found on 2026-12-26 while the keyboard's layout was read (T1774). On a Mac nothing is missing.

Three things are to be settled first, on a page with a proposal:

- which key it is on a PC's keyboard, where the Windows key lies in another place than Command;
- what apps of other makers get, which know only Control;
- what the screen writes for it on each keyboard.

## Choice

You are right, we had settled this: the person chooses Command or Control, and on a PC Command is the Windows key. It is written down now (D257), and I should not have asked it again.

Two things are still open:

**1. Which of the two does a new computer start with?** I would go by its keyboard: Command on a Mac's, Control on a PC's. It can be changed in Settings at any time, and the setup asks nothing.

**2. For someone who chose Command: what does it do in apps made by others, a browser for example?** Those apps know only Control. I would make Command work there too: copy, paste, save, undo, new tab. The desktop hands the app the form it understands. In terminals only copy and paste, so that Control-C still stops a program.

For it: one habit everywhere, as on a Mac. Against it: in some apps we will guess wrong, so Settings needs a list of exceptions, and their own menus go on writing Ctrl+C.

For someone who chose Control nothing is translated: every app works as it does on Windows.

1. Yes to both
2. Yes, and the setup asks which of the two
3. Yes to the start, but in others' apps only copy, cut and paste
4. Yes to the start, but others' apps keep Control

Lean: 1

## Done when

- [ ] A page says which key is Command on a Mac's keyboard and on a PC's, what an app of another maker gets for it, and what stays Control's; the owner has chosen
- [x] In our own apps on our desktop Command-C copies, and menus, buttons and the list of shortcuts name the key as it is
- [ ] The same holds in every app of another maker as far as the owner's choice goes, and a terminal keeps Control-C for itself

## Log

- 2026-12-26T21:22Z assigned: t1796-command-key
- 2026-12-26T21:22Z started
- 2026-12-26T21:22Z Branch kit/t1796-command-key from origin/main. Reading the command system, the renderer at its pin and the compositor's input before writing the page.
- 2026-12-26T21:26Z Read the command system, the renderer at its pin and the compositor. The renderer already has a per-runtime set of keys for a Mac (KeyPlatform). Two hosted trials started from kit/t1796-command-key-trial (never lands): a text field under the Mac's set, and two GTK windows with Command given as Control to one.
- 2026-12-26T21:29Z Trial 1, text field (hosted run 52011017222, 36 cases, run to its end): told the Mac's set of keys on Linux, the renderer's field copies, cuts, selects all and undoes with the logo key and takes Control-A, E, K as a Mac does, with no patch. Command with a Cyrillic letter does not copy. A first try at other makers' windows did not build (no libudev in the job's container); it now runs on a kit run's compositor (52011404282).
- 2026-12-26T21:34Z Trial 2, our field as built, under our compositor (run 52011404282): with 'b' selected, Command-C replaced it with 'c', and Command-V with 'v'. Today a Mac habit destroys selected text. The other half (GTK and Qt windows) broke on my script and runs again.
- 2026-12-26T21:34Z Found in a trial under our compositor (52011404282): with text selected in one of our fields, Command-C replaces it with the letter c. So the part in our own apps is built at once and does not wait for the owner's answer, which is about PC keyboards and other makers' apps.
- 2026-12-26T21:37Z Trial 3, GTK 4 and Qt 6 (run 52011928576, run to its end): Command-A and C type their letters there too today; translating by combination selects, copies and pastes in both; a whole key given as Control is carried to the next window.
  - Page written: kit/docs/proposals/command-key.md on kit/t1796-command-key. Two questions for the owner at its end; our own apps (steps 1 and 2) need no answer.
- 2026-12-26T21:37Z Trial 3, GTK 4 and Qt 6 (run 52011928576, run to its end): Command-A and C type their letters there too today; translating by combination selects, copies and pastes in both; a whole key given as Control is carried to the next window.
  - Page written: kit/docs/proposals/command-key.md on kit/t1796-command-key. Two questions for the owner at its end; our own apps (steps 1 and 2) need no answer.
- 2026-12-26T21:37Z Plan for steps 1 and 2 sent to kit-coordinator; branch kit/t1796-own-apps made locally, nothing changed yet. Waiting for its answer on how the renderer patch lands.
- 2026-12-26T21:39Z asked: On our desktop Command is meant to be the key for shortcuts, as on a Mac. Our own apps are getting it now, that needs no answer. Two things are yours to choose: **1. Which key is Command on an ordinary PC keyboard?** I would take the key right next to the space bar, where your thumb is on a Mac. It says Alt. The Windows-logo key, one further out, then becomes Option. A switch in Settings turns it around for one keyboard. A Mac's keyboard stays as it is. **2. What does Command do in apps made by others, a browser for example?** Today it types the letter, so Command-C puts a c over the selected text. I would make it work there as on a Mac: copy, paste, save, undo, new tab. The desktop hands the app the form it understands. Terminals get only copy and paste, and Control-C still stops a program. What speaks against the second: there will be apps where we guess wrong, so Settings needs a list of exceptions. And their menus go on writing Ctrl+C. The whole page: kit/docs/proposals/command-key.md (1: Yes to both: the key next to the space bar, and Command works in every app; 2: The Windows-logo key is Command, and Command works in every app; 3: The key next to the space bar, but in others' apps only copy, cut and paste; 4: The key next to the space bar, and others' apps keep Control)
- 2026-12-26T21:43Z Steps 1 and 2 pushed to kit/t1796-own-apps: the compositor's line first (16648738b, desktop run 52012880110), then the framework (bbb462095) with the two renderer patches as proposed. In work: job 52012983775 and the compositor's check seen red without the line (run 52012886334).
- 2026-12-26T22:05Z Compositor check: run 52012880110 green with XDG_CURRENT_DESKTOP passed to shell pieces; run 52012886334 without that line red on exactly the B6 check, once on pixman and once on gles. Rebuilding the framework trial with the two proposed patches, and Files tests on x86_64.
- 2026-12-26T22:06Z kit/t1796-own-apps at 79da8e603: compositor passes XDG_CURRENT_DESKTOP, framework takes the logo key as Command on our desktop, two proposed renderer patches, docs and changes.md entry. First patched run: 19 of 20 command-key checks green, the 20th was a fault in the check (fixed). Running again with counts for the neighbors, the apps tests before and after, and the Files test on arm64.
- 2026-12-26T22:11Z Coordinator's four points done on kit/t1796-own-apps (main merged): Option types nothing on our desktop and AltGr still does, one mac_keys() helper in the renderer patch, the worker has the native module before the app's modules load, a sentence on Rust apps. Trial job with planted faults running.
- 2026-12-26T22:49Z arm64 (gh-52017498795): command-key 27 of 27 green on the patched build. Faults each red on their own lines: told it is elsewhere (12, ours only), German layout told US (AltGr only), worker's native-module line removed (written-at-load only), Option rule removed (the 3 Option checks). Neighbors 182 PASS 0 FAIL; unit tests commands/components/react/canvas green, tsc 0, Files 7/7. apps package not judged there (the rebuilt module has no test hooks). Same job now on x86_64.
- 2026-12-26T23:15Z x86_64 (gh-52020515293): the same as arm64, line for line: command-key 27 of 27, the same faults red (12, 1, 1, 3), neighbors 182/0, unit tests and tsc green, Files 7/7. Patches and commit texts sent to the coordinator. Step 1 and 2 are ready for the pin.
- 2026-12-26T23:28Z The two changes to the renderer are in its next pin, pin-2026-12-26u, and the whole is in the next joint tree. Types and all plain tests pass there; its whole run is still to come.
- 2026-12-27T01:31Z checked: In our own apps on our desktop Command-C copies, and menus, buttons and the list of shortcuts name the key as it is
- 2026-12-27T01:31Z On main (bdbc2b254), the first step: Command is the key for shortcuts in our own apps on our desktop. The key on a PC's keyboard and the apps of other makers wait for the owner's choice.
- 2026-12-27T13:42Z answered: We've already discussed this before: it will be offered whether the Meta key is CMD or CTRL so that people coming from windows can use CTRL like they're used to. But if they choose Command on a PC, it should use the Windows keu.
- 2026-12-27T13:43Z asked: You are right, we had settled this: the person chooses Command or Control, and on a PC Command is the Windows key. It is written down now (D257), and I should not have asked it again. Two things are still open: **1. Which of the two does a new computer start with?** I would go by its keyboard: Command on a Mac's, Control on a PC's. It can be changed in Settings at any time, and the setup asks nothing. **2. For someone who chose Command: what does it do in apps made by others, a browser for example?** Those apps know only Control. I would make Command work there too: copy, paste, save, undo, new tab. The desktop hands the app the form it understands. In terminals only copy and paste, so that Control-C still stops a program. For it: one habit everywhere, as on a Mac. Against it: in some apps we will guess wrong, so Settings needs a list of exceptions, and their own menus go on writing Ctrl+C. For someone who chose Control nothing is translated: every app works as it does on Windows. (1: Yes to both; 2: Yes, and the setup asks which of the two; 3: Yes to the start, but in others' apps only copy, cut and paste; 4: Yes to the start, but others' apps keep Control)
- 2026-12-27T13:46Z D257 read. Page kit/docs/proposals/command-key.md rewritten on kit/t1796-choice (the switch, Control in our apps, the desktop's shortcuts, steps). No code. Plan sent to kit-coordinator.
- 2026-12-27T13:58Z Tried (run 52118734277): the portal front end passes a settings namespace of ours and its change signal to an app, also from a Flatpak sandbox. The choice can be told that way. Now the renderer's switch both ways, on the fork's popup-release-grab.
- 2026-12-27T14:05Z Built on kit/t1796-keyboard-choice (head 97d2864d2): keyboard.json, the helper family and its source in JavaScript, the portal's namespace, the compositor's reading of it; and the renderer's switch both ways as a proposed patch. Being tried now on hosted runners, faults included.
- 2026-12-27T14:23Z Found: on popups and layer surfaces, with Command chosen, Control with a letter delivers no key (in today's pin). A small renderer patch is proposed beside the switch; its proof is running.
- 2026-12-27T15:57Z Steps 1 and 2 handed to the coordinator: kit/t1796-keyboard-choice faf1a6ed5 (desktop run 52130785048 green on arm64). The renderer's switch is proven on a window, a popup, a layer surface and with a key held (hosted run 52126330196). Step 3 waits for the coordinator's reading.
- 2026-12-27T16:03Z Step 1 changes asked for: the compositor reads the key's file on a thread of its own (957cdcdf5), with a check in the keyboard layout step. Desktop run 52134490069 and the fault trial gh-52134521934 are under way. Plan for step 3 sent to the Kit coordinator.
- 2026-12-27T16:08Z Fault seen caught: with the file also read on the loop (gh-52134521934), the step fails 1, 'the start does not wait for the file' (got control after 1.46 s); the other four T1796 lines pass. Step 3 is written on kit/t1796-live-key (2c702b60c), on the switch's pin for trial; kit run 52135214990.
- 2026-12-27T16:28Z Desktop run 52134490069 on 957cdcdf5 is green on arm64: compositor parts, portal, scanout and touchpad each end with 0 failed, and the five lines about the key's file pass. x86_64 started by hand: run 52137638682.
- 2026-12-27T16:44Z Step 2 is on kit/t1796-keyboard-choice (51699f8b0): the pin at command-switches 904cb592, the one call passes true, the license index moved (the new commit changes .rs files only, so no notice changed). Runs: kit 52139605329, switch proof gh-52139586566 (arm64) and gh-52139602421 (x86_64). Step 3 merged with it (3a0eba91d), kit run 52139682590; its first run had not run command-key at all (I had put the part in a shard that does not exist).
- 2026-12-27T18:02Z Step 3's check seen red with each fault (gh-52147425831): the app's code not told, 8 lines; the renderer not told, 3 lines; a start that waits, the first-frame line. Clean 52 PASS. First frame with the watch 163.1 ms median, without 163.4 ms, 40 starts each in turn. x86_64 of kit run 52143225910 under way.
- 2026-12-27T18:14Z Step 3 handed in: kit/t1796-live-key at 71f0e7042, kit run 52143225910 green on arm64 and x86_64 (command-key 52 PASS, 0 FAIL on each).
- 2026-12-27T18:17Z Step 3 (our own apps follow the choice while they run) read and accepted for the forty-fourth version, at 71f0e7042: green on both processor types, 52 checks each. Steps 4 and 5 wait for the owner's answer.
- 2026-12-27T18:41Z Steps 1 and 2 are on main with 993d12960: the kept choice, and a renderer that can switch while a program runs. Step 3 is joined to the forty-fourth's tree.
- 2026-12-27T20:22Z Step 3 is on main with 263f8fea7: our own apps follow the choice of Command or Control while they run. Steps 4 and 5 wait for the owner's answer.
