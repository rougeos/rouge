---
id: T143
title: Quick launcher with very fast search: apps first, then files, with arithmetic and unit conversion (D174)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-18
updated: 2027-01-01T10:01Z
---

## Goal

The desktop has a quick launcher with very fast search (D174):
- one key opens it, typing finds and starts an app at once;
- it also finds files through the index service, and does simple operations such as arithmetic and unit conversion.

Apps first.

Design it before building: what it searches at launch, how results are ranked, the speed it must meet (measured from the key press to the results on screen), and how it stays that fast.

## Choice

Which form for the quick launcher (Q168)?

Three candidates are live in the canvas under Prototypes / Desktop, 'Desktop: quick launcher (compare)':

type, use the arrows, Return and Escape;

the 'Files arrive: 150 ms later' switch shows that a late result never changes what Return opens.

Six more entries show the cases side by side.

All three behave the same: apps first, then files, calculations and conversions as rows; nothing animates; rows do not change under the pointer.

The research is kit/design/launcher.md.

This goes with the app grid's question (T204): if you pick the GNOME kind here, the app grid's candidate C is the same surface.

Smaller points you can answer in a note: whether the empty field shows nothing (the agent's pick) or the recent apps; whether Command-1 to 9 open the n-th row; whether it keeps the last text when opened again.

1. C: a bar attached under the middle of the menu bar, two-line rows, grows with its results (the agent's pick)
2. A: a panel in the middle of the screen with a preview of the selected row, as Spotlight from 2014 to 2024
3. B: a small menu from a search item at the menu bar's end, as Spotlight before 2014
4. None of these: the GNOME kind, search and the app grid in one overview (T204's C)

## Answer

- 2026-12-19T00:13Z wrote: Answered by the owner's choice of the combined launcher (T219, D99), given in conversation on 2026-12-18: "Combined launcher looks good as a starting point." The quick launcher is the large search field at the top of the app grid's panel, not a separate surface.

## Done when

- [ ] A design agreed with the owner: the key, what is searched, ranking, the speed targets and how they are measured (Q168)
- [ ] Apps: the launcher opens and finds an installed app as fast as the target says, measured
- [x] Arithmetic and unit conversion in the launcher
- [ ] Files, through the base system's index service (the OS task named in D174)

## Log

- 2026-12-18T05:17Z assigned: kit coordinator
- 2026-12-18T05:17Z Taken by the kit coordinator from the OS coordinator, who recorded D174. Queued behind the work in flight (the look, the drag delay, menus, cursors);
  - it starts with the design the first item asks for, and needs the command system (T094) and a text field with results list that already exist in the component library.
- 2026-12-18T05:18Z The owner, the same day: "Haven't decided yet if we'll go more for a spotlight type thing, or more of a gnome type UI."
  - So the form is open (Q168): a panel over the current screen, or an overview of the whole screen with search in it. The goal's "one key opens it" is the coordinator's wording, not a choice of form
- 2026-12-18T05:18Z The owner, the same day: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up."
  - Speed is the first constraint of the design (D174): targets with numbers, measured in every build, and a source that cannot answer within the target is not added to the list
- 2026-12-18T06:52Z From the OS coordinator, for the launcher's design:
  - the file index (T144) is proposed as a Unix socket in the user's runtime folder that only the session's shell (session.slice) and our own Files app may use, with a small binary protocol:
  - Query {seq, flags, text} answered by one or more Results {seq, batch, last};
  - a Query with a higher seq cancels the one in progress; Open {seq, index} records a pick for ranking.
  - Measured index side at 1 million files: about 1 ms worst case for 3 or more characters, so the launcher's own lay-out and drawing are what the keystroke-to-screen time will be made of.
  - The design is in build/file-index/design.md (not tracked yet); six product questions are with the owner on T144
- 2026-12-18T10:23Z From the OS coordinator: the owner answered the file index's questions (D175) and added a rule that is the launcher's to keep: 'We also need to make sure we nail the UI interactions.
  - There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed (what Siri does in macOS in 2026).'
  - The index's side: every answer carries its query's number and open names a row of one numbered answer; the index answers within 10 ms at worst, so file results can be in the first picture.
  - Hidden files are not returned; one or two characters show apps and recent files first
- 2026-12-18T10:25Z Noted by the kit coordinator for the launcher's design: the list on screen when a key is pressed is the list the key acts on (the owner's rule through D175);
  - the launcher names the numbered answer its rows came from when it opens one, and a late answer never reorders rows under a selection that the user has moved.
- 2026-12-18T22:14Z The owner, 2026-12-18: "In the same way that you started explorations for system overlays, let's also start explorations for: - Notifications + notification center (let's consider multiple options, the one on the right like macOS, but also the one on the middle like Gnome).
  - Feel free to look at more OSes for inspirations. - Spotlight-like launcher. - App launcher (app-grid type launcher)."
  - The second item is this task's first: candidates for the launcher's form and behaviour with made-up results in the canvas, for the owner to choose (Q168 a), with the rules already given (speed first; the list on screen when a key is pressed is the list the key acts on).
  - Given to an agent.
- 2026-12-18T22:15Z assigned: launcher agent
- 2026-12-18T22:15Z started
- 2026-12-18T22:19Z The owner, 2026-12-18, on the hover rule: "No-hover is not a 100% rule. More of a general design principle.
  - Notifications are not \"normal\" UI anyway."
  - (D62, refined.) Hover may be used where the surface is not an ordinary control and it is the better design; each use is named with its reason in the report.
- 2026-12-18T22:19Z Started on branch kit/t143. Plan: research in kit/design/launcher.md;
  - three candidates in kit/apps/prototypes/launcher/ (A a centered panel with a preview pane, B a drop-down from a search item at the menu bar's end, C a bar under the middle of the menu bar that grows as results come);
  - a results list of its own on the library's template list so T204's overview can host it. Hover: per the owner's refinement, decided per case; the rows will not follow the pointer (reasons in the doc).
- 2026-12-18T22:29Z Research written (kit/design/launcher.md draft): Spotlight in three eras, GNOME, Windows Start, Run box and PowerToys, KRunner, ChromeOS, Alfred, Raycast, LaunchBar, rofi, fuzzel, Albert, Ulauncher;
  - sizes, keys, grouping, and why each is slow or jumpy (late providers taking the first place: GNOME issues 104 and 7076).
  - Candidates built in kit/apps/prototypes/launcher/ (field, results list, preview, panel, the state hook with the late-answer rule) with 7 canvas entries;
  - one additive prop on desktop.tsx (statusEnd, an item after the clock, for B's search item). Remote: type check, structure test (3 pass) and 8 new unit tests pass at b5d2a581.
  - Hover decided: result rows do not track the pointer (reasons in the doc).
- 2026-12-18T22:37Z Behaviour check launcher_checks (17 checks: focus on open and on reopen, roles and names, arrows, Return on the row shown, a calculation copied, No Results, Escape clears then closes, late files appended under the apps with the selection and the opened row unchanged) passes on the remote machine at the branch head;
  - the 7 entries render in light and dark there (snapshot 0 failed).
  - Found on the way: an input's autoFocus does not move the focus to a field mounted after the window's first frame; the field focuses itself in a layout effect (native.focus).
- 2026-12-18T22:59Z Workflow run 50403183189 (first): behaviour shards passed;
  - two faults found and fixed: the late-answer entry's four frames reached outside the stage (checks.mjs),
  - and the first-frame check failed on the live entry because the launcher's field taking the focus made the desktop prototype's Messages thread lay out again (reproduced 4/4 on the remote machine, gone without the focus; the live entry now shows the Files window alone).
  - Remote: first-frame passes 3/3, snapshots and checks clean. Second run started on 8156cfbe.
- 2026-12-18T23:17Z Workflow run 50406296990 on 8156cfbe passed (arm64: build, unit and pictures, conformance with the first-frame check, both behaviour shards).
  - Pictures of the 7 launcher entries read in light and dark: nothing cut or off the stage.
  - First item's work is ready for the coordinator's look: kit/design/launcher.md (research, candidates, late-answer rule, speed targets, recommendation C and the proposed inbox question), entries under Prototypes/Desktop 'Desktop: quick launcher ...'.
  - Not sent to the owner: the question is the coordinator's to ask.
- 2026-12-18T23:19Z Candidates landed on main as e7848ce9 (branch run 50406296990 read: 7 arm64 jobs green; merged by the coordinator with the app grid's lines kept beside the launcher's in desktop.tsx, behaviour.py, behaviour.sh and the design index; merged tree type-checked, structure 3/3, the launcher's, the app grid's and the style rules' unit tests 18/18; the two behaviour parts run together for the first time on main's run).
  - The owner's canvas took the 7 entries with no restart (healthy, 191 entries).
  - The coordinator looked at the Mac renderer's pictures: the live entry in dark and the 'apps with files and a calculation' cases in light, all three candidates legible and inside their stages.
  - The question is in the owner's inbox.
- 2026-12-18T23:19Z asked: Which form for the quick launcher (Q168)? Three candidates are live in the canvas under Prototypes / Desktop, 'Desktop: quick launcher (compare)': type, use the arrows, Return and Escape;
  - the 'Files arrive: 150 ms later' switch shows that a late result never changes what Return opens. Six more entries show the cases side by side.
  - All three behave the same: apps first, then files, calculations and conversions as rows; nothing animates; rows do not change under the pointer. The research is kit/design/launcher.md.
  - This goes with the app grid's question (T204): if you pick the GNOME kind here, the app grid's candidate C is the same surface.
  - Smaller points you can answer in a note: whether the empty field shows nothing (the agent's pick) or the recent apps; whether Command-1 to 9 open the n-th row;
  - whether it keeps the last text when opened again.
  - (1: C: a bar attached under the middle of the menu bar, two-line rows, grows with its results (the agent's pick);
  - 2: A: a panel in the middle of the screen with a preview of the selected row, as Spotlight from 2014 to 2024;
  - 3: B: a small menu from a search item at the menu bar's end, as Spotlight before 2014;
  - 4: None of these: the GNOME kind, search and the app grid in one overview (T204's C))
- 2026-12-19T00:13Z answered: Answered by the owner's choice of the combined launcher (T219, D99), given in conversation on 2026-12-18: "Combined launcher looks good as a starting point."
  - The quick launcher is the large search field at the top of the app grid's panel, not a separate surface.
- 2026-12-19T00:13Z The owner's choice (D99) settles the form (Q168 (a)): the search lives at the top of the app grid's panel.
  - This task keeps the rest: speed targets and how they are measured, ranking, the file index through the base system's service, and the build as a piece of the shell after brick 3 of specs/kit-plan.md.
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. The owner called the combined launcher 'good as a starting point' (2026-12-19); building it for real waits for the shell pieces on the image
- 2026-12-23T11:01Z The owner, 2026-12-23 (T607): "Having an app's menu items show in the quick launch is a nice add (let's try it!)." It has a task of its own, which uses this launcher; the search should leave room for a third kind of result beside apps and files.
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: the launcher is on the image. Left: arithmetic and units among the results.
- 2026-12-27T23:20Z assigned: kit-coordinator
- 2026-12-27T23:20Z Back in the queue: it can go on since today, and nobody is at work on it yet.
- 2026-12-28T15:44Z The item "arithmetic and unit conversion" has an agent of its own (t143-launcher-sums): the look and the keys are those of the launcher the owner chose (T219).
- 2026-12-28T15:44Z Arithmetic and units (t143-launcher-sums): started on kit/t143-sums. Found: nothing JavaScript can call writes the clipboard (only a text field's own Copy/Cut, through the renderer). Asked kit-coordinator before building a way. The reader is being written meanwhile.
- 2026-12-28T15:52Z Arithmetic and units: built on kit/t143-sums (9897c90f6): the reader (src/sums.ts) with Node tests, the row, native.copy, a behaviour check in the launcher's part, four canvas entries. On the Mac: types pass, 24 launcher tests, 18 faults put into the reader all caught; about 20 µs a letter typed. Hosted job gh-52330439675 running (native build, behaviour, faults, pictures).
- 2026-12-28T16:22Z Found while checking: a shell surface's field (the launcher's) does not paste, a window's does. Not this branch's sums; it is T2429 (t2060-lists), and the sums' check leaves it out.
- 2026-12-28T17:03Z Sums, job gh-52338280390: the launcher's sums checks and the shell part pass (launcher's one red line is T2396), pictures drawn, 4 of 5 faults caught. The fifth (answer put before the apps in the key list) moved Return without moving what is drawn selected; the check now presses Return and needs the app to start (01a362f93). Being run in gh-52343194792.
- 2026-12-28T17:13Z Arithmetic and unit conversion: ready for the 65th at 01a362f93 on kit/t143-sums. gh-52343194792: all sums checks pass, the fifth fault is now caught. Launcher field paste stays T2429. Not on main yet.
- 2026-12-28T17:13Z Kit coordinator: the sums are read, looked at in pictures and accepted for the 65th build (01a362f93).
- 2026-12-28T19:56Z checked: Arithmetic and unit conversion in the launcher
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Sums and units in the launcher, after apps and files. Left: files, through the base's index.
- 2027-01-01T10:01Z The owner, 2027-01-01: "Track ideas from this to possibly add to our launcher: https://anoma.ly/switchblade/" (tracked as child task).
