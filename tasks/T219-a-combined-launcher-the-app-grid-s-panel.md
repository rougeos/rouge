---
id: T219
title: A combined launcher: the app grid's panel with the quick launcher's search
status: in-progress
owner: app grid agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:33Z
parent: T204
---

## Goal

The owner, 2026-12-18, after seeing the app grid's candidates (T204) and the quick launcher's (T143): "Let's maybe try a combined app launcher + quick launcher. A little bit like the windows start menu. Essentially, Option B of the app grid launcher, always centered above the dock (or in the middle of the screen of opened from a keyboard shortcut, or if the dock in auto-hiding). But with the big search of the quick launcher instead of a small textbox. When opened, the search is selected so the user can just start typing."

A new candidate beside the existing ones, built from their parts: nothing the owner has already seen changes.

## Done when

- [ ] A new live entry in the canvas under Prototypes / Desktop: the app grid's panel (candidate B) with the quick launcher's large search field in place of the small one; the field has the keyboard when it opens; typing shows the quick launcher's results in the panel
- [ ] Its place: centered above the dock when opened from the dock; in the middle of the screen when opened by a key or when the dock hides itself; a switch in the entry for each
- [ ] A behaviour check for the focus on open, typing, the arrows, Return and Escape; the candidates the owner has already seen are unchanged
- [ ] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-18T23:24Z started
- 2026-12-18T23:24Z Started on branch kit/t219 from origin/main (12fd1fba). Reading the quick launcher's parts (launcherField, launcherResults, useLauncher) to reuse them in a new panel.
- 2026-12-18T23:26Z Plan: a new component app-grid/combinedLauncher.tsx that hosts useLauncher (the launcher's state, keys and search) with the launcher's large field (LauncherField, center) and its results list (LauncherResults), and B's grid parts (AppGrid, PageDots, FolderPanel). Small additive props on shared parts, each defaulting to today's behavior: appSection and useLauncher take the apps to search (default the launcher's catalog), LauncherField takes its key list, LauncherResults a fixed height, Desktop a hasDock flag. Keyboard: the field keeps the focus; nothing selected on open (a switch for 'first app selected'); Down from the field enters the grid, Up from its top row returns to the field; with text, Up and Down are the results', Left and Right the caret's.
- 2026-12-18T23:32Z Built app-grid/combinedLauncher.tsx (with combinedApps.ts, combinedScreen.tsx, combinedLauncher.canvas.tsx: a live entry and 11 cases) and the check combined_checks. On the remote machine: type check passes, structure, style-rule, appGrid and launcher unit tests pass, combined 19 of 19, app_grid 14 of 14 and launcher 18 of 18 behaviour checks pass. Writing the doc section next, then a workflow run.
- 2026-12-18T23:32Z Pushed 7b71d513 without [skip ci] for a workflow run; the doc's section 9 in kit/design/app-grid.md and a pointer from launcher.md written.
- 2026-12-18T23:33Z Workflow run on 7b71d513 started; waiting for it (about 15 minutes). Baseline pictures of main downloaded to compare the entries already seen.
