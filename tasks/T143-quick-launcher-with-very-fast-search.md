---
id: T143
title: Quick launcher with very fast search: apps first, then files, with arithmetic and unit conversion (D174)
status: in-progress
owner: launcher agent
area: kit
created: 2026-12-18
updated: 2026-12-18T22:59Z
---

## Goal

The desktop has a quick launcher with very fast search (D174): one key opens it, typing finds and starts an app at once; it also finds files through the index service, and does simple operations such as arithmetic and unit conversion. Apps first. Design it before building: what it searches at launch, how results are ranked, the speed it must meet (measured from the key press to the results on screen), and how it stays that fast.

## Done when

- [ ] A design agreed with the owner: the key, what is searched, ranking, the speed targets and how they are measured (Q168)
- [ ] Apps: the launcher opens and finds an installed app as fast as the target says, measured
- [ ] Arithmetic and unit conversion in the launcher
- [ ] Files, through the base system's index service (the OS task named in D174)

## Log

- 2026-12-18T05:17Z assigned: kit coordinator
- 2026-12-18T05:17Z Taken by the kit coordinator from the OS coordinator, who recorded D174. Queued behind the work in flight (the look, the drag delay, menus, cursors); it starts with the design the first item asks for, and needs the command system (T094) and a text field with results list that already exist in the component library.
- 2026-12-18T05:18Z The owner, the same day: "Haven't decided yet if we'll go more for a spotlight type thing, or more of a gnome type UI." So the form is open (Q168): a panel over the current screen, or an overview of the whole screen with search in it. The goal's "one key opens it" is the coordinator's wording, not a choice of form
- 2026-12-18T05:18Z The owner, the same day: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up." Speed is the first constraint of the design (D174): targets with numbers, measured in every build, and a source that cannot answer within the target is not added to the list
- 2026-12-18T06:52Z From the OS coordinator, for the launcher's design: the file index (T144) is proposed as a Unix socket in the user's runtime folder that only the session's shell (session.slice) and our own Files app may use, with a small binary protocol: Query {seq, flags, text} answered by one or more Results {seq, batch, last}; a Query with a higher seq cancels the one in progress; Open {seq, index} records a pick for ranking. Measured index side at 1 million files: about 1 ms worst case for 3 or more characters, so the launcher's own lay-out and drawing are what the keystroke-to-screen time will be made of. The design is in build/file-index/design.md (not tracked yet); six product questions are with the owner on T144
- 2026-12-18T10:23Z From the OS coordinator: the owner answered the file index's questions (D175) and added a rule that is the launcher's to keep: 'We also need to make sure we nail the UI interactions. There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed (what Siri does in macOS in 2026).' The index's side: every answer carries its query's number and open names a row of one numbered answer; the index answers within 10 ms at worst, so file results can be in the first picture. Hidden files are not returned; one or two characters show apps and recent files first
- 2026-12-18T10:25Z Noted by the kit coordinator for the launcher's design: the list on screen when a key is pressed is the list the key acts on (the owner's rule through D175); the launcher names the numbered answer its rows came from when it opens one, and a late answer never reorders rows under a selection that the user has moved.
- 2026-12-18T22:14Z The owner, 2026-12-18: "In the same way that you started explorations for system overlays, let's also start explorations for: - Notifications + notification center (let's consider multiple options, the one on the right like macOS, but also the one on the middle like Gnome). Feel free to look at more OSes for inspirations. - Spotlight-like launcher. - App launcher (app-grid type launcher)." The second item is this task's first: candidates for the launcher's form and behaviour with made-up results in the canvas, for the owner to choose (Q168 a), with the rules already given (speed first; the list on screen when a key is pressed is the list the key acts on). Given to an agent.
- 2026-12-18T22:15Z assigned: launcher agent
- 2026-12-18T22:15Z started
- 2026-12-18T22:19Z The owner, 2026-12-18, on the hover rule: "No-hover is not a 100% rule. More of a general design principle. Notifications are not \"normal\" UI anyway." (D62, refined.) Hover may be used where the surface is not an ordinary control and it is the better design; each use is named with its reason in the report.
- 2026-12-18T22:19Z Started on branch kit/t143. Plan: research in kit/design/launcher.md; three candidates in kit/apps/prototypes/launcher/ (A a centered panel with a preview pane, B a drop-down from a search item at the menu bar's end, C a bar under the middle of the menu bar that grows as results come); a results list of its own on the library's template list so T204's overview can host it. Hover: per the owner's refinement, decided per case; the rows will not follow the pointer (reasons in the doc).
- 2026-12-18T22:29Z Research written (kit/design/launcher.md draft): Spotlight in three eras, GNOME, Windows Start, Run box and PowerToys, KRunner, ChromeOS, Alfred, Raycast, LaunchBar, rofi, fuzzel, Albert, Ulauncher; sizes, keys, grouping, and why each is slow or jumpy (late providers taking the first place: GNOME issues 104 and 7076). Candidates built in kit/apps/prototypes/launcher/ (field, results list, preview, panel, the state hook with the late-answer rule) with 7 canvas entries; one additive prop on desktop.tsx (statusEnd, an item after the clock, for B's search item). Remote: type check, structure test (3 pass) and 8 new unit tests pass at b5d2a581. Hover decided: result rows do not track the pointer (reasons in the doc).
- 2026-12-18T22:37Z Behaviour check launcher_checks (17 checks: focus on open and on reopen, roles and names, arrows, Return on the row shown, a calculation copied, No Results, Escape clears then closes, late files appended under the apps with the selection and the opened row unchanged) passes on the remote machine at the branch head; the 7 entries render in light and dark there (snapshot 0 failed). Found on the way: an input's autoFocus does not move the focus to a field mounted after the window's first frame; the field focuses itself in a layout effect (native.focus).
- 2026-12-18T22:59Z Workflow run 50403183189 (first): behaviour shards passed; two faults found and fixed: the late-answer entry's four frames reached outside the stage (checks.mjs), and the first-frame check failed on the live entry because the launcher's field taking the focus made the desktop prototype's Messages thread lay out again (reproduced 4/4 on the remote machine, gone without the focus; the live entry now shows the Files window alone). Remote: first-frame passes 3/3, snapshots and checks clean. Second run started on 8156cfbe.
