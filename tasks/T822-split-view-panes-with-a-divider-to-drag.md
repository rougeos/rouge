---
id: T822
title: Split view: panes with a divider to drag
status: done
owner: t822-split-view
area: kit
created: 2026-12-23
updated: 2026-12-28T19:22Z
preview: canvas kit/t822-split-view: Panels: Files with a preview; Panels: Messages with a thread; Panels: Mail; Panels: a narrow window
---

## Goal

Panes with a divider the person can drag, for Files, Mail, Notes, Settings and the Tasks app.

Today every app lays out its panes itself, with fixed widths. The drag rules exist (D233, T135) and name this case: each pane keeps its least width, and a sidebar dragged past half of it collapses.

The widths are the app's to keep, in its database (D501), as with a table's columns.

## Thread

- 2026-12-23T15:48Z agent, iteration 1: Panes with a divider you can drag, for Files, Mail, Notes, Settings and Tasks
  - Drag the edge between two panes. The sidebar stops at its least width, and hides when you go on past half of it. The button in the toolbar brings it back as wide as it was
  - Press Tab until the divider has the focus: the arrows move it, Return hides the sidebar
  - The line under each window shows what an app would keep: the width changes once, when you let go
  - 1. Widths: the sidebar is 200, at least 160. The list of messages is 260, from 200 to 400. I would keep them
  - 2. The focus on a divider is a thin yellow outline along its whole height. I would keep it
  - 3. A double press on a divider does nothing today. I would have it hide the sidebar, as Return does
  - 4. The toolbar's button hides and shows the sidebar at once. I would have it slide
  - your turn: a yes to all four, or what to change
- 2026-12-26T09:07Z owner: Yes, that works. But our multi-panel apps, will look more like the files app with multiple panels, not like the examples you built here. So let's sure I test on that instead.
- 2026-12-26T09:07Z agent, state: seen
- 2026-12-26T09:07Z agent, state: working on it: the split view on panels like the Files app's, with the four points built in
- 2026-12-26T09:11Z agent, state: the panels are drawn: Files with a preview, Messages, Mail and a narrow window. I look at them in pictures first, a few minutes
- 2026-12-26T09:14Z agent, iteration 2: the split view on panels, as in Files: the sidebar on the window's own background, and rounded panels beside it. Four windows: Files with a preview, Messages with a thread, Mail, and Files in a narrow window
  - Drag the gap between two panels. There is no line: the pointer changes over the gap, and Tab puts the yellow outline in it
  - Hide the sidebar with the toolbar's button, or with a double press on its edge: the panels slide over it, and back. A drag still hides it too
  - The gap is 8 pt, the same as the window's margin around the panels. A hidden sidebar leaves no gap: the first panel moves to the margin
  - Not built: a panel at the end with a width of its own. Today the last panel takes the room that is left, so when the window grows in Files, the preview grows and the list stays. I would build it, so that a preview or a thread can keep its width and the list or the conversation grows
  - Waiting for: is the panels' look right, and do you want that last point?
- 2026-12-27T01:47Z owner: Yeah that's better. For the sidebar resizer, the area might be too much to the right. It should be more between the sidebar item and the panel. Or is that not possible because of scrollbars?
- 2026-12-27T01:47Z agent, state: seen
- 2026-12-27T01:47Z agent, state: seen: I look at where the sidebar's scroll bar and the resizer can both fit
- 2026-12-27T01:51Z agent, state: trying it: the whole room between the items and the panel resizes, except while the scroll bar shows
- 2026-12-27T02:19Z agent, iteration 3: the sidebar's resizer is now between the sidebar's items and the panel: all of that space, 10 pt, and nothing on the panel itself
  - It is possible with the scroll bar, which lies in the same space. While the scroll bar is hidden, the space resizes. While it shows, just after you scroll or while the pointer is on it, it takes the pointer, so you can still grab it
  - Try it in Files with a preview: its sidebar is now long enough to scroll. Scrolling with the pointer on the resizer works too
  - The older examples without panels are gone
  - Still open from last time: today the last panel takes the room that is left, so in Files the preview grows with the window and the list stays. I would let a panel at the end keep a width of its own, so that the list or the conversation grows instead
  - Waiting for: does the resizer feel right now, and do you want that last point?
- 2026-12-28T13:13Z owner: That works! Good job.
  - For the panel size, I think that will depend on app logic. Some apps will want to keep a fixed size (files), others might want to keep both panel to the same total ratio. Others might grow only the last panel.
- 2026-12-28T13:20Z agent: Thank you. It is being built with the three ways, and each app says which it wants: a panel that keeps its width while another grows, panels that keep their ratio, or only the last one growing. Nothing to do for you.

## Done when

- [x] A design in a few lines, with what an author writes for two and for three panes, read by the coordinator and the apps coordinator
- [x] Two and three panes, a least and a preferred width for each, a sidebar that collapses and comes back, the pointer's shape on the divider, the keyboard
- [x] The app is told the widths at the end of a drag, and gives them back at the next start
- [x] A design round with the owner before the checks; then green on both architectures

## Log

- 2026-12-23T14:50Z assigned: t135-draggable
- 2026-12-23T14:50Z started
- 2026-12-23T14:50Z On it. The design comes first: what an author writes for two and for three panes, to the coordinator and the apps coordinator.
- 2026-12-23T14:52Z The design is sent to the coordinator and the apps coordinator. Nothing is built.
  - An author writes `<SplitView>` with a `<SplitPane>` for each pane, two or three. One pane has no width and takes the rest; every other has a least width, the width the person prefers, and a divider at its end.
  - The app gets the width once, at the release. Hidden is apart from the width, so a sidebar comes back as wide as it was.
  - In a narrow window the panes are drawn narrower and the preferred widths stay.
  - The divider is a Tab stop, moved with the arrows, as the table's separator.
  - To prove first: a drag begun in a window too narrow, the cost of a frame beside long wrapped text, and the divider beside a scroll bar.
  - Asked: whether a first app needs a pane at the end (an inspector), and which app adopts it first.
- 2026-12-23T14:53Z The coordinator: `onResize` comes once, at the release (D501). The three trials come first, then the design's final form. Work branch `kit/t822-split-view`, from `main`.
- 2026-12-23T14:53Z Apps reviewed the proposed interface in #6479. Files can adopt the two-pane form first. No trailing inspector is required for the current Files and Preview designs. Keep preferred width and collapse state separate. Test focus transfer, a named divider and keyboard changes.
- 2026-12-23T14:56Z The apps coordinator read the design: Files first, two panes, and no pane at the end for now. Notes can exercise the long document later.
  - They ask for keyboard changes, Escape with no write, a hidden pane reopened by the toolbar, the focus going to the content when the focused pane hides, and an accessible name from the pane's label. All are in.
  - A first form is written, on `kit/t822-split-view`; its types check, nothing has run yet. One change to the design came out of it: the panes are given as a list, as the table's columns are, not as children.
  - A divider lies over the start of the next pane, and elements paint in tree order, so that next pane draws it and must know the one before.
  - The three trials run in remote job `20261223-145643-8f81`.
- 2026-12-23T15:00Z Files' agent read the first form and found a fault: in a window too narrow, a key that moves nothing would have replaced the preferred width. Fixed.
  - A hidden pane is now hidden with React's `Activity`: it keeps its state, and should be out of the Tab order. A check will hold that.
  - The content card takes its inset at the start by itself when the pane before it is hidden.
  - Still to do: the divider's value and limits as drawn, for assistive technology, and where the focus goes when the pane that has it hides.
  - None of it has run yet; the types check.
- 2026-12-23T15:01Z Where the focus goes when a pane hides, settled with Files' agent and the table's: to the first element of the content that asks for the focus at the start (`shouldAutoFocus`). No ref to pass, and nothing changes in the table.
  - Only if the focus was in the hidden pane or on its divider.
  - A small addition to the framework finds that element (`native.focusStart`), with a unit test that passes.
  - Return on a divider hides its pane.
  - Not yet run in a window.
- 2026-12-23T15:06Z The first trial job (`20261223-145643-8f81`) gave no answer: the framework and the trial's app built, and my script stopped at its first line, reading the panes from the accessibility tree, where they are not.
  - The script is rewritten: it reads what is drawn, and one trial that fails no longer stops the others.
  - It runs again as `20261223-150607-ce93`, now on `5608d39c5`, so the later changes (keys, hiding, the focus) run in a window for the first time too.
- 2026-12-23T15:37Z The three trials of the first form ran on the build machine (job 20261223-150607-ce93, at 5608d39c5): every one came out as the design needs it.
  - A window too narrow (560 wide, 300 preferred): the pane is drawn 240 wide, a drag of 60 inward ends at 180, and no frame goes back, with the app free and with it busy 40 of every 50 ms.
  - Long text beside the divider: at 200 KB of wrapped text a frame's update takes 2.0 ms at the median and 3.1 at the 95th percentile, against 1.0 and 2.1 at 1 KB.
  - The scroll bar beside the divider: the divider takes the press from 4 points before the line to 2 after it, and the scroll bar everything before that.
  - One thing corrected since (c5d6f7a74): the divider told assistive technology the preferred width, not the one drawn. It now tells the drawn width and how far it can go, worked out by one function with its own tests.
  - Under way: a trial of three panes, both dividers, in four window widths (job 20261223-153705-e5d5).
- 2026-12-23T15:39Z The design's final form is sent to the kit and the apps coordinators, with the three trials' figures.
  - New on the branch (9cb4591e6), checked by types only: a 1 pt line between panes that share a surface, the divider's focus ring, and four canvas entries for the owner's round.
  - The three-pane trial has not run. I stopped my waiting job to put more into it, and the build machine then refused the new one for space (14 GB free, a run needs 15). The coordinator is asked where to run it.
- 2026-12-23T15:42Z The kit coordinator approved the design as written, with the two cases the apps coordinator asked for: a drag cancelled past the hiding point, and one brought back to where it began in a narrow window, change nothing that is kept.
  - Four points go to the owner in one round, once I have looked at the entries myself: the widths, the divider's focus ring, a double press on the divider, and whether a sidebar slides when the toolbar hides it.
  - Next: one hosted run of the remaining trials and the entries' pictures, when its tool is on main.
- 2026-12-23T15:43Z The remaining trials and the four entries' pictures run on a hosted arm64 runner (gh-51372325549), at 6a859e114, with main merged and the native module of an earlier run.
- 2026-12-23T15:46Z The remaining trials pass on Linux arm64 (gh-51372325549, at 6a859e114).
  - Three panes, in windows 1000, 870, 800 and 720 wide: drawn as the arithmetic says, to the point. Both dividers drag, stop at their limits, and the sidebar hides and comes back at its width.
  - Nothing kept changes when a drag comes back to where it began, or is cancelled past the hiding point, in a narrow window. The divider now says 240 there, the width drawn, and not 300.
  - The first trial gives the same result as before with the new arithmetic: no frame goes back.
  - The entries' pictures are looked at in light and dark. Three had no room around their window: corrected, and drawn again (gh-51372912733).
- 2026-12-23T15:48Z preview: canvas kit/t822-split-view: Split view: two panes; Split view: three panes; Split view: a narrow window; Split view: a line between the panes
- 2026-12-23T15:48Z The design round is open for the owner: four entries, and four points with what I would do for each. All four entries have been looked at, and the preview is set. The window itself has not been opened on the owner's Mac.
  - No check is written until the owner says the design is right.
- 2026-12-26T09:07Z The owner answered iteration 1: "Yes, that works. But our multi-panel apps, will look more like the files app with multiple panels, not like the examples you built here. So let's sure I test on that instead."
  - I read the yes as the four points as proposed: the widths, the divider's focus outline, a double press hides the sidebar, the toolbar's button slides it.
  - The design is not declared right yet: they want to try it on panels that look like Files'. The next iteration is that.
- 2026-12-26T09:08Z The kit coordinator (#10813) on the owner's remark: one layout for every app, the panel. The sidebar is on the window's material as in Files, and beside it are rounded content panels with the material between them; the divider is that gap, with no line.
  - To show: Files with a second panel, Messages, Mail, and a narrow window. The thread says which gap is chosen, and whether a hidden panel leaves its gap.
  - The four points are settled by the owner's yes; the panels' look is the new question. main is merged first.
- 2026-12-26T09:11Z Panels are built (f98feda13), main merged: a pane can be a panel, the gap between two panels is the divider, a double press hides the sidebar, and hiding or showing it slides on the standard's Resize.
  - Four new entries: Files with a preview, Messages with a thread, Mail, a narrow window. The earlier ones stay until the owner has seen these.
  - A hosted trial and the entries' pictures run (gh-51926465027).
- 2026-12-26T09:14Z preview: canvas kit/t822-split-view: Panels: Files with a preview; Panels: Messages with a thread; Panels: Mail; Panels: a narrow window
- 2026-12-26T09:14Z Iteration 2 is posted, on f98feda13. The hosted trial passes (gh-51926465027, arm64, a real window): the gap between the panels is 8 pt and is the divider; the button and a double press slide, 32 different places on the way, always in one direction and with the panels together; nothing slides after a drag; two presses within one slide end as the last one says.
  - The four entries are looked at in pictures, light and dark between them, and the focus outline in the gap.
  - Not seen: the preview window on the owner's Mac. Not tried: pressing a divider while it slides, x86_64.
  - Asked in the thread: a panel at the end with a width of its own.
- 2026-12-27T01:48Z The owner on iteration 2 (2026-12-27, in the thread): "Yeah that's better. For the sidebar resizer, the area might be too much to the right. It should be more between the sidebar item and the panel. Or is that not possible because of scrollbars?"
  - The panels are the layout; the sidebar's press area is to move left. I am reading what the scroll bar takes there.
- 2026-12-27T01:51Z Head e1cdfdd0b: the sidebar's divider is now the 10 points between its items and the panel (it was 4 before the panel's edge to 3 after it).
  - The scroll bar is in that same room (6 points wide, 3 from the panel). A bar that is not showing takes no press, so the two meet only while it shows: then the divider steps aside to the panel's edge, from 3 points before it to 3 after.
  - A trial runs (gh-52040517629): which place takes a drag with the bar hidden and shown, and whether the wheel still scrolls the sidebar with the pointer on the divider.
- 2026-12-27T01:59Z The trial gh-52040796171 (Linux arm64, e1cdfdd0b), a sidebar 200 wide with its panel at 200:
  - Bar hidden: a press at 191, 194, 197 or 199 resizes; at 187, 189 (the items) and 201 (the panel) it does not. A drag of 20 is 20 wider or narrower on every step, from each place.
  - Bar showing: a press at 191, 194 or 196 is the bar's; at 198 and 201 it resizes.
  - Not shown yet: the wheel with the pointer on the divider (the list was already at its end, so that step proves nothing). Asked again in gh-52041287941.
  - An earlier run that hid the sidebar was the trial's own fault: the input tool reads a fractional coordinate as 0.
- 2026-12-27T02:02Z The first arrangement (e1cdfdd0b, the divider over the sidebar's list) has two faults, seen in gh-52041287941: the wheel does nothing with the pointer on the divider, and the divider comes back over the scroll bar while the pointer rests on it.
  - Changed in 3fc781130: the divider lies under the sidebar's list, whose rows now end where it begins. The wheel and a bar that shows are then the list's own, with no timers. Trial: gh-52041649733.
- 2026-12-27T02:06Z gh-52041649733 (3fc781130): the wheel over the divider now scrolls the sidebar as over a row, but no press reached the divider. The sidebar's box takes the keyboard's focus, and such a box takes the presses over all of its area.
  - Changed in c20e0e2e6: the box ends with the rows, and only the list inside it goes on to the panel, for its scroll bar. Trial: gh-52042129539.
- 2026-12-27T02:11Z gh-52042129539 (c20e0e2e6, Linux arm64): the sidebar's divider is the 10 points between its items and the panel.
  - Bar hidden: a press at 191, 194, 197 or 199 of 200 resizes, exactly with the pointer; at 187, 189 and 201 it does not.
  - Bar showing: none of the presses there resizes, and a press at 194 pages the list, so it is the bar's. It widens and stays while the pointer rests on it (2.5 s).
  - The wheel over the divider scrolls the sidebar as over a row (the same picture).
  - The four entries' pictures are the same as before, byte for byte.
  - The older entries without panels are removed (44da049e4). A last trial grabs the bar itself: gh-52042631662.
- 2026-12-27T02:14Z gh-52042631662: the scroll bar can be grabbed at every place tried from 188 to 199, and the list follows. A double press in the room hides the sidebar, and the arrow keys on the divider change the width.
  - Found before posting: a List in a sidebar (the Messages entry) had the old fault, its divider out of reach. It gets the same arrangement now. The Files entry's sidebar is long enough to scroll.
- 2026-12-27T02:19Z Iteration 3 posted at 2ef6cadcd.
  - gh-52042986552 (f3ee31b46, Linux arm64): a List in a sidebar resizes, scrolls and gives way to its scroll bar as a Sidebar does. The pictures of Messages and Mail are unchanged; Files and the narrow window differ by the longer sidebar.
  - Not seen yet: the pointer's shape over the room, x86_64, the preview on the Mac.
  - To settle before landing: Tab reaches the sidebar's divider before the sidebar's items; other content in a sidebar's pane that takes the focus up to the panel would cover the divider.
- 2026-12-28T13:20Z assigned: t822-split-view
- 2026-12-28T13:20Z The owner declares the design right, on iteration 3 (2026-12-28 13:13Z, in the thread): "That works! Good job."
  - "For the panel size, I think that will depend on app logic. Some apps will want to keep a fixed size (files), others might want to keep both panel to the same total ratio. Others might grow only the last panel."
  - The design is frozen at 2ef6cadcd: the four entries Panels: Files with a preview, Messages with a thread, Mail, a narrow window.
  - Values it holds: 8 pt between two panels, which is the divider; the 10 pt between a sidebar's items and the panel, which is the sidebar's divider while the scroll bar is hidden; the sidebar 200 wide, at least 160; a list of messages 260, at least 200; the focus a ring in the gap; a double press or Return hides the sidebar; hiding by the button slides on Resize.
  - New, and the app's to say: how the panes share the room when the window's width changes. The three ways are proposed to the coordinators before they are built.
- 2026-12-28T13:23Z main is merged (9165a90b9): the canvas is main's, whole; nothing of the branch's own was in it.
  - How panes share the room is proposed to the kit and the apps coordinators, and not built yet.
  - A pane keeps a width in points, or a share of the room that the widths leave; exactly one says neither and takes what is left.
  - So a divider always changes one pane's one number, and that is what the app is told at the release and gives back at the next start.
  - New against the branch: the share, and a pane with a width after the one that takes the rest (Files' preview).
- 2026-12-28T13:25Z Both coordinators say yes to the proposal as written (2026-12-28 13:24Z), with no field to add. To hold in the checks:
  - A share given back at the next start, in a window of the same size, draws the divider on the same pixel; how many places a share is kept to is said.
  - A drag begun while the shares are held at their least width: what is kept is the size seen at the release.
  - Files, in ten window widths: the list grows and the preview does not change its width by a point.
  - From Apps: at Files' least window (680), the preview hidden and brought back, then the window made wider; a window's own narrowing is never told as a drag.
  - The canvas entries take the three rules (Files, Messages, Mail); no new question is posted to the owner.
- 2026-12-28T13:37Z The component is in its final form: `width`, `share` or neither, one takes the rest. Types and the plain tests pass (220).
  - The behavior part `split-view` is written; its first hosted trial is started, nothing of it has been seen yet.
- 2026-12-28T13:45Z The part is green on Linux arm64 (gh-52306868924): the three ways in ten widths each, both dividers, the same pixels after a restart, keys, the pointer's shape.
  - Started: the faults put back one by one, and six rounds of the part.
- 2026-12-28T14:05Z Six rounds of the part, 366 lines, all green (gh-52307767133). 21 of 22 faults put back turn their named line red (gh-52307747503).
  - The one that did not showed a wrong reason in a comment, not a hole in the part: a share's factor matters while its pane is hidden or dragged. Corrected, and tried again now.
  - The part took 127 s, so it is two: `split-view` in shard 1 and `split-view-keys` in shard 2, the shortest two by the last runs' logs.
  - Also running: the parts of the lists, the sidebar and the windows, which this change touches.
- 2026-12-28T14:25Z checked: A design in a few lines, with what an author writes for two and for three panes, read by the coordinator and the apps coordinator
- 2026-12-28T14:25Z checked: Two and three panes, a least and a preferred width for each, a sidebar that collapses and comes back, the pointer's shape on the divider, the keyboard
- 2026-12-28T14:25Z checked: The app is told the widths at the end of a drag, and gives them back at the next start
- 2026-12-28T14:25Z Head 27a57072b. All 23 faults turn their named line red (gh-52307747503, gh-52311131673); both parts green twice (gh-52311153704); 19 neighboring parts, 965 lines, no FAIL (gh-52311175093).
  - As a patch the piece applies cleanly on kit/joint-62; types and plain tests pass there.
  - The whole kit run with x86_64 and macOS is started; both are still unseen.
- 2026-12-28T14:27Z The coordinator takes head 27a57072b into the 63rd joint build and stopped this branch's own whole run (52314592744) before it judged anything.
  - x86_64 and macOS are therefore unseen until the 63rd's run. Nothing more is running here.
- 2026-12-28T14:55Z The 63rd's early run is red in the pictures: the slider under the split view's entries reads as off its track (run 52318696670). Looking at the pictures first.
- 2026-12-28T14:57Z The slider is drawn right and nothing covers it. It stood in the window's shadow: the check takes the color 2 pt above the knob as the ground, and the shadow gets lighter by about 36 levels over the knob's height.
  - The entry is repaired, not the check: the slider and its line stand over the window, where the shadow is faint. Branch `kit/t822-entry-controls`, on kit/joint-63; types and 253 plain tests pass. The picture checks run now.
- 2026-12-28T15:00Z Repaired: commit 73c411334 on `kit/t822-entry-controls`. The picture check passes on the five entries at both scales, 20 readings at 0 pt off (gh-52320435562).
  - That job is still red for another piece's entry, Drawn icons (T2386), which this entry's red had hidden. Told to the coordinator.
  - A run that does not stop at a red check looks for anything else (gh-52321050970).
- 2026-12-28T15:12Z The picture checks with no stop at a red one: 1355 pass, 8 fail, all of them the drawn icons' line at both scales (gh-52321050970). The repair of these entries is in kit/joint-63.
- 2026-12-28T15:28Z The repaired entries are in kit/joint-63. x86_64 and macOS are still unseen, until the 63rd's whole run.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T17:41Z Nothing of mine stands open here. The split view is on main with the 63rd, and the focus of a pane that hides (T2426) with the 64th.
  - The owner said of the design on 2026-12-28 'That works! Good job.', and the three ways of sharing the room that they asked for are built. Nothing waits for the owner.
  - Left is the last line of Done when: green on x86_64 and macOS, which I have not seen myself. The runs on main say it.
- 2026-12-28T19:22Z checked: A design round with the owner before the checks; then green on both architectures
- 2026-12-28T19:22Z done

## Result

The split view is in the library: two or three panes, each with a least and a preferred width, a sidebar that goes away and comes back, and three ways of sharing the room. The owner on 2026-12-28: "That works! Good job." On main with the 63rd build, the focus of a pane that hides (T2426) with the 64th, whose whole runs are green on both processors and on macOS.
