---
id: T204
title: Desktop: an app grid launcher, candidates to choose from
status: done
owner: app grid agent
area: kit
created: 2026-12-18
updated: 2026-12-27T21:33Z
---

## Goal

The owner, 2026-12-18: "In the same way that you started explorations for system overlays, let's also start explorations for: - Notifications + notification center (let's consider multiple options, the one on the right like macOS, but also the one on the middle like Gnome).

Feel free to look at more OSes for inspirations. - Spotlight-like launcher. - App launcher (app-grid type launcher)."

This task is the third item: the launcher that shows the installed apps as a grid of icons (macOS's Launchpad and its replacement, GNOME's app grid in its overview, iPadOS's App Library, Windows 11's Start, ChromeOS's launcher, and others worth reading):
- full screen or a panel,
- pages or one scrolling list,
- folders or categories,
- search in it or not,
- how it is opened and left,
- how it relates to the dock and to the quick launcher (T143; the owner has not decided between a Spotlight kind and a GNOME kind, where the grid and the search are one surface).

Candidates with made-up apps in the canvas, for the owner to choose.

## Choice

Which app grid launcher?

Four candidates are in the canvas under Prototypes / Desktop: 'Desktop: app grid launcher (compare)' is live (switches for the design, the number of apps, open or closed, and a pointer highlight), and 21 more entries show each case.

The research is kit/design/app-grid.md.

In all of them the first app is selected when it opens, the arrows, Return and typing work, Escape or a press outside leaves, nothing animates, and a tile does not change under the pointer unless the Pointer switch is on.

Not built yet, and yours to say if you want them:

folders made by the user and arranging apps by hand (today the system's apps come first, then alphabetical, with one system-made Utilities group);

one scrolling grid in place of pages;

which key opens it.

1. C, an overview where the search field and the grid are one surface, as GNOME (the agent's pick if the quick launcher takes the GNOME form)
2. A, full screen over a blurred desktop, as Launchpad (the agent's pick if the quick launcher is Spotlight-like)
3. B, a panel over the dock, as Windows 11's Start
4. D, a categorized list in a panel, as KDE's Kickoff

## Answer

- 2026-12-19T00:13Z wrote: Answered by the owner's choice of the combined launcher (T219, D99), given in conversation on 2026-12-18: "Combined launcher looks good as a starting point." The app grid is the panel over the dock (candidate B) with the quick launcher's search.

## Done when

- [x] A written comparison of how the main systems do it, in kit/design, with what each gets right and wrong and what the candidates take from them
- [x] Candidates in the canvas under Prototypes / Desktop, over the desktop prototype, with made-up apps (a few, about 40, about 150): at least a full-screen grid, a panel from the dock, and an overview where the grid and the search field are one surface;
  - folders or groups shown; light and dark; one inbox question for the owner
- [x] The chosen design built as a shell piece in the desktop prototype, opened and left by the keyboard and the pointer; what it needs from the base system listed for the OS coordinator

## Log

- 2026-12-18T22:15Z assigned: app grid agent
- 2026-12-18T22:15Z started
- 2026-12-18T22:18Z Started on branch kit/t204. Plan: research in kit/design/app-grid.md;
  - candidates in kit/apps/prototypes/app-grid/ (A full-screen grid over a blurred desktop, B a panel from the dock, C a GNOME-like overview where the search field and the grid are one surface, D a list with automatic categories),
  - all over the desktop prototype, made-up apps in three sets (12, about 40, about 150);
  - a behaviour check beside overlay_checks.
- 2026-12-18T22:18Z For the launcher agent (T143), so that C's field and T143's results can become one surface later:
  - (1) the results list takes its query as a prop and returns rows synchronously for the text it was given, each row carrying the number of the answer it came from (D175's rule: the list on screen when a key is pressed is the list the key acts on);
  - (2) the app rows are the same records the grid shows (an id, a name, an icon, a tint), so that one press of Return opens the same app whether it is shown as a tile or as a row;
  - (3) a way to say 'apps only, laid out as tiles' (the grid) or 'every kind, as rows' (the results), so that typing in C can swap the grid for the results in place without moving the field;
  - (4) the keyboard's place passed in and out (selected id), so that Up from the first row can return to the field and Escape clears the text before it closes.
  - C filters the made-up apps by name with a plain function and does none of this ranking.
- 2026-12-18T22:19Z The owner, 2026-12-18, on the hover rule: "No-hover is not a 100% rule. More of a general design principle.
  - Notifications are not \"normal\" UI anyway."
  - (D62, refined.) Hover may be used where the surface is not an ordinary control and it is the better design; each use is named with its reason in the report.
- 2026-12-18T22:28Z First draft pushed on kit/t204 (f4a371d9): four candidates (A full screen, B panel over the dock, C overview, D list) in kit/apps/prototypes/app-grid/, a live entry and 21 case entries under Prototypes/Desktop, app_grid_checks in the prototypes' behaviour test, a unit test of the data and the keys.
  - Remote: type check, structure test and the unit test pass. Workflow run started; behaviour check running on the remote machine.
- 2026-12-18T22:35Z Behaviour check app_grid_checks:
  - 12 of 12 pass on the remote machine at 661474cd (keyboard place at opening, arrows across rows and columns matched against the drawn bounds, Down stops at the last row, Return opens, typing filters, Escape clears then leaves, a group opens and Escape closes it first, roles: a dialog named Apps, a grid named Apps of 5 rows of buttons named by their apps);
  - pointer checks added at 7e?; research written in kit/design/app-grid.md.
  - Waiting for workflow run 50401807388's pictures (its jobs queued about 10 minutes for runners).
- 2026-12-18T22:46Z Pictures of run 50401807388 (at f4a371d9) read, light and dark: A, B and D lay out as intended;
  - fixed from them: C's names unreadable on the scrim in the light appearance (C now on A's material), D's sidebar cut a category name (wider).
  - The run's unit job failed on the hover allow-list (the tile's Pointer knob): added there with its reason. Pointer checks pass on the remote machine (14 of 14 app_grid checks).
  - New run started on the fixes.
- 2026-12-18T23:04Z checked: A written comparison of how the main systems do it, in kit/design, with what each gets right and wrong and what the candidates take from them
- 2026-12-18T23:04Z Workflow run 50404493049 at 60b23e58 passed (arm64: build, unit and pictures, conformance, both behaviour shards, the shard guard; x86_64 and macOS not asked for). The 14 app_grid checks pass there.
  - Its pictures of the 22 entries were read, light and dark, after two fixes found in the earlier run's (C's material, D's sidebar) and one more (B's and D's plates 8 pt clear of the dock).
  - Correction to an earlier line: the pointer checks were added at 7a? read: at the commit after 661474cd. Item 2 is ready for the coordinator's look; the inbox question's text is in the report.
  - Recommendation: C, the overview with the quick launcher's field, if T143 takes the GNOME form; A if Spotlight. Done here; branch kit/t204 for review.
- 2026-12-18T23:04Z Correction to the two earlier lines that name the pointer checks' commit: they landed in the commit after 661474cd on kit/t204 and are in every run since.
- 2026-12-18T23:05Z Candidates landed on main as 9bb4ff06 (run 50404493049 read: 7 arm64 jobs green; merged tree type-checked; one made-up app word replaced by the coordinator before landing, 'Painter', since the first collided with a name that is kept out of the repository).
  - The owner's canvas took the 22 entries with no restart (healthy, 184 entries).
  - The coordinator looked at the Mac renderer's pictures of A, B, C and D with the everyday set, light and dark: names legible, the grid and the plates clear of the dock and the menu bar, the first app selected.
  - The question is in the owner's inbox.
- 2026-12-18T23:05Z checked: Candidates in the canvas under Prototypes / Desktop, over the desktop prototype, with made-up apps (a few, about 40, about 150): at least a full-screen grid, a panel from the dock, and an overview where the grid and the search field are one surface;
  - folders or groups shown; light and dark; one inbox question for the owner
- 2026-12-18T23:05Z asked: Which app grid launcher?
  - Four candidates are in the canvas under Prototypes / Desktop: 'Desktop: app grid launcher (compare)' is live (switches for the design, the number of apps, open or closed, and a pointer highlight), and 21 more entries show each case.
  - The research is kit/design/app-grid.md.
  - In all of them the first app is selected when it opens, the arrows, Return and typing work, Escape or a press outside leaves, nothing animates, and a tile does not change under the pointer unless the Pointer switch is on.
  - Not built yet, and yours to say if you want them: folders made by the user and arranging apps by hand (today the system's apps come first, then alphabetical, with one system-made Utilities group);
  - one scrolling grid in place of pages;
  - which key opens it. (1: C, an overview where the search field and the grid are one surface, as GNOME (the agent's pick if the quick launcher takes the GNOME form); 2: A, full screen over a blurred desktop, as Launchpad (the agent's pick if the quick launcher is Spotlight-like); 3: B, a panel over the dock, as Windows 11's Start; 4: D, a categorized list in a panel, as KDE's Kickoff)
- 2026-12-19T00:13Z answered: Answered by the owner's choice of the combined launcher (T219, D99), given in conversation on 2026-12-18: "Combined launcher looks good as a starting point."
  - The app grid is the panel over the dock (candidate B) with the quick launcher's search.
- 2026-12-19T00:13Z The owner's choice (D99): one launcher, the panel over the dock with the quick launcher's search.
  - Open in D99: selection on open, recent or pinned apps, the key, sizes on other screens, folders and arranging. Built as a piece of the shell after brick 3 of specs/kit-plan.md.
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. The app grid became part of the combined launcher (see T143); kept until that is built
- 2026-12-27T21:33Z checked: The chosen design built as a shell piece in the desktop prototype, opened and left by the keyboard and the pointer; what it needs from the base system listed for the OS coordinator
- 2026-12-27T21:33Z done

## Result

The owner chose the combined launcher, and it is a piece of the desktop: opened and left by the key and the pointer, over the installed apps (T972).
