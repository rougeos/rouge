---
id: T822
title: Split view: panes with a divider to drag
status: in-progress
owner: t135-draggable
area: kit
created: 2026-12-23
updated: 2026-12-23T15:48Z
waiting: the owner
preview: canvas kit/t822-split-view: Split view: two panes; Split view: three panes; Split view: a narrow window; Split view: a line between the panes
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

## Done when

- [ ] A design in a few lines, with what an author writes for two and for three panes, read by the coordinator and the apps coordinator
- [ ] Two and three panes, a least and a preferred width for each, a sidebar that collapses and comes back, the pointer's shape on the divider, the keyboard
- [ ] The app is told the widths at the end of a drag, and gives them back at the next start
- [ ] A design round with the owner before the checks; then green on both architectures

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
