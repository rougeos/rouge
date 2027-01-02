---
id: T3055
title: Software: Find selects the words that are already in the search field
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:01Z
parent: T3035
---

## Goal

Command-F moves the keyboard to Software’s search field, and leaves the old words there with the cursor beside them. The usual behaviour is that they are selected, so that typing replaces them.

Files, Notes and Task Manager are to be looked at too, so that Find does the same in each.

## Done when

- [x] In each of our apps with a search field, Command-F selects what is in it, and typing replaces it
- [x] A test in each app, seen to fail where it was not so

## Log

- 2027-01-01T12:19Z started: Read in the code of desktop 91: only Software has Command-F. Files, Notes, Task Manager and Settings have a search field and no key for it. - So each of them gets Find in its Edit menu, with Command-F, by one way for all; Software is the pattern. - A second press, or a press with old words in the field, selects them. - For desktop 92.
- 2027-01-01T12:19Z t3055-find: work started on branch kit/t3055-find from kit/joint-91.
- 2027-01-01T12:26Z t3055-find: pushed kit/t3055-find. Two Kit commits: SearchField takes a Find command and selects its words; an open Dialog takes its window's commands. One apps commit for the five apps. Types and the five apps' suites pass on the Mac; the new tests fail without the change. Hosted runs next.
- 2027-01-01T12:26Z t3055-find: added a real-window check to Software that typing replaces what Find selected. Pushed; the whole kit run, both processors, started.
- 2027-01-01T12:28Z t3055-find: waiting on kit run 53138281687 for the branch.
- 2027-01-01T12:28Z First version read by the coordinator (kit/t3055-find, 4d7e6956bb).
  - The library’s search field takes the app’s Find command: it gets the keyboard and selects its words. Files, Notes, Task Manager, Settings and Software use it, each with Find in its Edit menu.
  - Task Manager, Notes and Settings get the usual Edit menu with it.
  - Open: whether keys still work in a dialog as before, and a smaller change in Software.
- 2027-01-01T12:31Z t3055-find: pushed kit/t3055-find-2, which replaces kit/t3055-find. The Dialog change is out: it took Quit and Close from an app that handles them itself. Software no longer re-indents its window. Runs started.
- 2027-01-01T12:32Z t3055-find: waiting on kit run 53138794070 for kit/t3055-find-2.
- 2027-01-01T12:35Z Kit has read the library’s part and takes it. Files, Notes, Task Manager and Software get Command-F in desktop 92.
  - Settings follows once an open dialog holds back the window’s commands by itself, in every app (T3058, Kit).
- 2027-01-01T12:36Z t3055-find: Kit's changes made on kit/t3055-find-2 (head 52a65b87). Settings' Find is on kit/t3055-settings and waits for T3058; its test is red at the dialog step until then. Runs: the kit run and Files' whole suite on Linux (gh-53139348148).
- 2027-01-01T13:08Z t3055-find: one red so far in kit run 53139320445, the window order after Quit in Files, which is Kit's T3057. Reading the rest.
- 2027-01-01T13:17Z t3055-find: ready at 52a65b87 on kit/t3055-find-2, without Settings.
  - Kit run 53139320445, both processors: one red, arm64 files-restore.quit-command-q.back (T3057, known). The same check passes on x86_64.
  - The real-window Find checks of Software pass on both processors.
  - Files' whole suite on Linux arm64: 1008 of 1009, 1 skipped, 0 failed (gh-53139348148).
  - Settings' Find is on kit/t3055-settings (5cdffa5b94) and waits for T3058.
- 2027-01-01T13:17Z Read and accepted by the coordinator for desktop 92: kit/t3055-find-2, 52a65b8792. Command-F in Software, Files, Notes and Task Manager.
  - Whole kit run 53139320445 on both processors, with one red that is known and not of this piece (the order of windows, T3057). Files’ whole suite on Linux: 1008 passed, 1 skipped.
  - Notes and Task Manager have the usual Edit menu now.
  - Settings is built on kit/t3055-settings and waits for T3058.
  - Left: seen on an installed image.
- 2027-01-01T13:20Z Read by kit's coordinator and joined into desktop 92 (50b073839b): Software, Files, Notes and Task Manager. Settings' Find waits for T3058
- 2027-01-01T13:21Z Kit has joined it into desktop 92 (kit/joint-92, 50b073839b).
- 2027-01-01T13:40Z An open dialog now holds the window’s commands by itself (T3058, in desktop 92), so Find in Settings is being finished for 92 too.
- 2027-01-01T13:41Z t3055-find: merged joint-92 into kit/t3055-settings (dc865bde). Types pass and Settings' suite passes, 162 of 162, the behind-a-dialog step included. Kit run 53146470306 started, both processors.
- 2027-01-01T14:20Z t3055-find: read kit run 53146470306 on dc865bde. arm64 and macOS all green, and the desktop run 53146470208 passes. One red on x86_64: files-restore.quit-desktop.back, Files' window order after Quit (the T3057 family). The branch changes only Settings.
- 2027-01-01T14:20Z Settings’ part is done and read by the coordinator: kit/t3055-settings, dc865bde57. Its window checks pass on both processors (53146470306); the one red is the order of Files’ windows after the desktop’s Quit (T3057). Handed to Kit as the last piece of desktop 92.
- 2027-01-01T15:07Z checked: In each of our apps with a search field, Command-F selects what is in it, and typing replaces it
- 2027-01-01T15:07Z checked: A test in each app, seen to fail where it was not so
- 2027-01-01T15:07Z done
- 2027-01-01T17:46Z Image 42, x86_64 hosted (runs 53171716428, 53173215669): in Files, Notes and Task Manager, Control-F selects what is in the field and typing replaces it. Settings and Software in further runs.
- 2027-01-01T18:01Z Image 42, x86_64 hosted (runs 53173105239, 53175569636): Software and Settings too: Control-F selects the field's words and typing replaces them. Right in all five apps.
- 2027-01-01T18:01Z checked: In each of our apps with a search field, Command-F selects what is in it, and typing replaces it

## Result

Command-F goes to the search field and selects its words in Software, Files, Notes, Task Manager and Settings. Notes, Task Manager and Settings have the usual Edit menu. On main with desktop 92 (466f14c760), checked in real windows on both processors.
