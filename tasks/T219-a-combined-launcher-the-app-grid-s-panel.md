---
id: T219
title: A combined launcher: the app grid's panel with the quick launcher's search
status: done
owner: app grid agent
area: kit
created: 2026-12-18
updated: 2026-12-19T00:13Z
parent: T204
---

## Goal

The owner, 2026-12-18, after seeing the app grid's candidates (T204) and the quick launcher's (T143): "Let's maybe try a combined app launcher + quick launcher.

A little bit like the windows start menu.

Essentially, Option B of the app grid launcher, always centered above the dock (or in the middle of the screen of opened from a keyboard shortcut, or if the dock in auto-hiding).

But with the big search of the quick launcher instead of a small textbox. When opened, the search is selected so the user can just start typing."

A new candidate beside the existing ones, built from their parts: nothing the owner has already seen changes.

## Choice

The combined launcher you asked for is in the canvas: Prototypes / Desktop, 'Desktop: combined launcher (compare)', live.

The app grid's panel with the quick launcher's large search:

the field has the keyboard as soon as it opens;

nothing typed shows the apps in pages;

typing shows apps, files and calculations in the same panel, which keeps one size (560 by 488 pt).

Switches: opened from the dock's button (above the dock), by a key (middle of the screen), by a key with the dock hidden; the number of apps; files arriving late; and whether an app is selected on open.

Eleven more entries show the cases.

If you take it, it answers the app grid's question (T204) and the quick launcher's (T143) together.

Still open after that, for a note if you have a view: recent or pinned apps above the grid when nothing is typed; which key opens it.

1. Take it, with nothing selected on open: Return on an empty field opens nothing, Down goes into the grid (the agent's pick)
2. Take it, with the first app selected on open: Return opens it at once
3. Keep the two apart: an app grid and a separate quick launcher, chosen from the earlier candidates

## Answer

- 2026-12-19T00:13Z option 1: Take it, with nothing selected on open: Return on an empty field opens nothing, Down goes into the grid (the agent's pick); Given in conversation with the coordinator, 2026-12-18: "Combined launcher looks good as a starting point." Recorded as D99; whether an app is selected on open was not said, so the prototype's default (nothing selected) stays as a default, not a decision.

## Done when

- [x] A new live entry in the canvas under Prototypes / Desktop: the app grid's panel (candidate B) with the quick launcher's large search field in place of the small one;
  - the field has the keyboard when it opens; typing shows the quick launcher's results in the panel
- [x] Its place: centered above the dock when opened from the dock; in the middle of the screen when opened by a key or when the dock hides itself; a switch in the entry for each
- [x] A behaviour check for the focus on open, typing, the arrows, Return and Escape; the candidates the owner has already seen are unchanged
- [x] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-18T23:24Z started
- 2026-12-18T23:24Z Started on branch kit/t219 from origin/main (12fd1fba). Reading the quick launcher's parts (launcherField, launcherResults, useLauncher) to reuse them in a new panel.
- 2026-12-18T23:26Z Plan: a new component app-grid/combinedLauncher.tsx that hosts useLauncher (the launcher's state, keys and search) with the launcher's large field (LauncherField, center) and its results list (LauncherResults), and B's grid parts (AppGrid, PageDots, FolderPanel).
  - Small additive props on shared parts, each defaulting to today's behavior: appSection and useLauncher take the apps to search (default the launcher's catalog), LauncherField takes its key list, LauncherResults a fixed height, Desktop a hasDock flag.
  - Keyboard: the field keeps the focus; nothing selected on open (a switch for 'first app selected');
  - Down from the field enters the grid, Up from its top row returns to the field; with text, Up and Down are the results', Left and Right the caret's.
- 2026-12-18T23:32Z Built app-grid/combinedLauncher.tsx (with combinedApps.ts, combinedScreen.tsx, combinedLauncher.canvas.tsx: a live entry and 11 cases) and the check combined_checks.
  - On the remote machine: type check passes, structure, style-rule, appGrid and launcher unit tests pass, combined 19 of 19, app_grid 14 of 14 and launcher 18 of 18 behaviour checks pass.
  - Writing the doc section next, then a workflow run.
- 2026-12-18T23:32Z Pushed 7b71d513 without [skip ci] for a workflow run; the doc's section 9 in kit/design/app-grid.md and a pointer from launcher.md written.
- 2026-12-18T23:33Z Workflow run on 7b71d513 started; waiting for it (about 15 minutes). Baseline pictures of main downloaded to compare the entries already seen.
- 2026-12-19T00:08Z Workflow run 50413583725 on 2c8fec75 passed (arm64: build, unit-pictures, conformance, behaviour-1, behaviour-2).
  - The run before (50411128902) failed only on the live entry reaching past its stage; the switches were put in four rows and the readout beside the screen.
  - Pictures read in light and dark: the live entry, nothing typed, 'ma', the calculation, no result, the group open, the middle of the screen without the dock.
  - The entries already seen are unchanged: every app grid launcher picture (88), quick launcher picture (28) and other desktop picture (20) decodes to the same image data as main's run 50411385555.
- 2026-12-19T00:08Z checked: A new live entry in the canvas under Prototypes / Desktop: the app grid's panel (candidate B) with the quick launcher's large search field in place of the small one;
  - the field has the keyboard when it opens; typing shows the quick launcher's results in the panel
- 2026-12-19T00:08Z checked: Its place: centered above the dock when opened from the dock; in the middle of the screen when opened by a key or when the dock hides itself; a switch in the entry for each
- 2026-12-19T00:08Z checked: A behaviour check for the focus on open, typing, the arrows, Return and Escape; the candidates the owner has already seen are unchanged
- 2026-12-19T00:08Z Items 1 to 3 done on kit/t219 at 2c8fec75; ready for the coordinator's look. The question for the owner is in the report.
- 2026-12-19T00:10Z Landed on main as 2f90fa1c (branch run 50413583725 read: 7 arm64 jobs green; merged by the coordinator with the notifications' and the lock screen's lines in desktop.tsx, behaviour.py and behaviour.sh; merged tree type-checked, unit tests 22/22).
  - The owner's canvas took the 12 entries with no restart (healthy, 214 entries).
  - Candidates already shown unchanged on the Mac: the 29 launcher and app grid entries rendered before and after, 58 of 58 pictures identical.
  - The coordinator looked at the live entry (light: the panel above the dock over the Files window, the large field with its caret, 5 by 4 apps, page dots) and at 'ma' typed (dark: apps then files in the same panel at the same size).
  - The question is in the owner's inbox.
- 2026-12-19T00:10Z checked: Looked at by the coordinator on main and put to the owner
- 2026-12-19T00:10Z asked: The combined launcher you asked for is in the canvas: Prototypes / Desktop, 'Desktop: combined launcher (compare)', live.
  - The app grid's panel with the quick launcher's large search: the field has the keyboard as soon as it opens; nothing typed shows the apps in pages;
  - typing shows apps, files and calculations in the same panel, which keeps one size (560 by 488 pt).
  - Switches: opened from the dock's button (above the dock), by a key (middle of the screen), by a key with the dock hidden; the number of apps; files arriving late;
  - and whether an app is selected on open. Eleven more entries show the cases.
  - If you take it, it answers the app grid's question (T204) and the quick launcher's (T143) together.
  - Still open after that, for a note if you have a view: recent or pinned apps above the grid when nothing is typed; which key opens it.
  - (1: Take it, with nothing selected on open: Return on an empty field opens nothing, Down goes into the grid (the agent's pick);
  - 2: Take it, with the first app selected on open: Return opens it at once;
  - 3: Keep the two apart: an app grid and a separate quick launcher, chosen from the earlier candidates)
- 2026-12-19T00:13Z answered: option 1 (Take it, with nothing selected on open: Return on an empty field opens nothing, Down goes into the grid (the agent's pick));
  - Given in conversation with the coordinator, 2026-12-18: "Combined launcher looks good as a starting point."
  - Recorded as D99; whether an app is selected on open was not said, so the prototype's default (nothing selected) stays as a default, not a decision.
- 2026-12-19T00:13Z done

## Result

The combined launcher is in the canvas on main (2f90fa1c) and the owner took it as the starting point (D99).

Building it as a piece of the shell belongs to T143 (the search, its speed and the file index) and T204 (the grid), after the compositor's brick.
