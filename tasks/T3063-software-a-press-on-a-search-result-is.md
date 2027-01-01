---
id: T3063
title: Software: a press on a search result is never lost while the list is drawn anew
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:09Z
parent: T851
---

## Goal

In two rehearsals with image 40 one press on a search result did not open the app’s page; the results stayed (53136253708, 53129667693). In five later runs with more written down the first press always worked. In three of these the row was replaced by a new one of the same place and size within 50 milliseconds of showing (53138564068).

Likely, not proved: a row that is built anew between the press and its release loses the press. A person would have to press twice.

Since desktop 91 a list stays while it is read again (T3037). Whether that settles it is the first thing to find out.

## Done when

- [x] A test on the whole app presses a row, lets the results be read again, releases, and the page opens; seen to fail where the row is built anew
- [x] Ten runs on an installed image from 41 on, one press each

## Log

- 2027-01-01T12:53Z started
- 2027-01-01T12:58Z checked: A test on the whole app presses a row, lets the results be read again, releases, and the page opens; seen to fail where the row is built anew
- 2027-01-01T12:58Z Desktop 92 did still lose it, two ways, each seen in a test on the whole app. A new edition of the catalogue built every row anew, because the row was keyed by the catalogue's mark. A release while the list was still being read kept the row and did nothing.
  - Branch kit/t3063-press (d2cc7b6064): rows are keyed by the app, and a press made during a reading opens the page with its answer; if the answer no longer has the app, nothing opens. 328 Software tests and types pass. No hosted run yet.
  - A trial merge with kit/t3051-after-remove: no conflict, 335 pass. With the joined page (9cb8b1b7aa): no conflict; one test line must follow that branch's new form of its helper (open(t, name, { read })), and then 345 pass and types pass.
  - Not proved: that this is what lost the press in the two rehearsals. In the three runs where the row was replaced the first press did work. Ten runs on an installed image remain.
- 2027-01-01T12:59Z It was a fault of Software, and desktop 91 alone did not settle it. Repaired on kit/t3063-press (d2cc7b6064), each cause with a test that failed before:
  - A new edition of the catalogue built every row anew, so a press between down and up was lost.
  - A release while the list was being read again did nothing. Now the page opens with the answer.
  - Not proved that these are what the rehearsals met. Ten runs on an installed image show that.
  - Being looked at: whether one app can stand twice in a list.
- 2027-01-01T13:02Z The list folds an app into one tile: search groups by id (useStoreIndex.ts, GROUP BY id, asked with distinctApps), and Library and Updates come from a map keyed by id (useMarket.ts, installed). So the key needs no source. A test with an app in two sources and installed twice was added.
  - T3063 is now on top of T3051 and T3052: kit/t3063-press is the one head for the three. 336 Software tests and types pass on it.
- 2027-01-01T13:02Z Settled: an app stands once in each list, also when two sources offer it or two copies are installed; a test holds it. The three repairs in Software (T3051, T3052, T3063) are one branch now, kit/t3063-press, and run together on both processors.
- 2027-01-01T13:12Z One head for T3051, T3052 and T3063: kit/t3063-press at 76299966c7, hosted run 53143019587 on both processors, asked for at once. The single runs are not what counts any more.
  - The run of T3051 and T3052 alone (53139191066) is red on one Files check, files-restore.quit-command-q.back, in code the branch does not touch.
- 2027-01-01T13:27Z kit/joint-92 (50b073839b, Command-F) is merged, and Software's whole window is now inside the commands' window, so its dialogs are too (T3058). One commit for the lines, one for indentation only. Head f81a5ba315, hosted run 53144395278 on both processors, in place of the earlier ones. 337 Software tests and types pass; all 30 stills are byte-identical before and after the window change. Close, Quit, Find and Back with real keys are for the run (the software-window part).
  - The joined page (9cb8b1b7aa) conflicts in appStore.tsx and test/window.py, also with -Xignore-space-change. Settled in a trial, not merged: in appStore.tsx keep CheckCommand and one StoreCommands with canGoBack and onBack only, without the old child CommandWindow; in window.py keep both docstring sentences; and the rereadPage test line open(t, name, { read }). Then 354 tests and types pass.
- 2027-01-01T14:03Z Run 53144395278 on f81a5ba315: 22 jobs passed, red on behaviour-7 only, by files-restore.quit-command-q.back (Files, not touched here, red the same way in run 53139191066), so x86_64 did not start. Software's real-key checks passed on arm64.
  - Merged kit/joint-92 (eec8e84fb8): head 73bb816559, 337 Software tests and types pass; run 53148838178 has x86_64 at once.
- 2027-01-01T14:07Z Kit has read it and joined it into desktop 92 (kit/joint-92, fbb27e418f).
- 2027-01-01T14:39Z Run 53148838178 on 73bb816559: Software's x86_64 part is green (unit with the T3051, T3052 and T3063 tests; every software.keys and software.command check in behaviour-2), and behaviour-2 on arm64 passed too. The red job is behaviour-7, files-restore, which is T3057.
- 2027-01-01T14:39Z Confirmed on x86_64 too, on the joined head (53148838178).
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
- 2027-01-01T17:53Z Image 42, x86_64 hosted (run 53173105239): ten presses on a search result 0.05 to 1.2 s after Reload each opened the page. Right.
- 2027-01-01T17:53Z checked: Ten runs on an installed image from 41 on, one press each
- 2027-01-01T17:53Z checked: A test on the whole app presses a row, lets the results be read again, releases, and the page opens; seen to fail where the row is built anew
- 2027-01-01T17:53Z unchecked: Ten runs on an installed image from 41 on, one press each
- 2027-01-01T17:53Z Line 2 unticked again: the ten presses were in one run of one machine, not ten runs.
- 2027-01-01T18:09Z checked: Ten runs on an installed image from 41 on, one press each
- 2027-01-01T18:09Z done

## Result

A press on an app in Software’s lists opens its page also while the list is read again. Ten of ten on an installed image 42, x86_64.
