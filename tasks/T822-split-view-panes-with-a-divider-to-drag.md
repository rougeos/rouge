---
id: T822
title: Split view: panes with a divider to drag
status: in-progress
owner: t135-draggable
area: kit
created: 2026-12-23
updated: 2026-12-23T15:06Z
---

## Goal

Panes with a divider the person can drag, for Files, Mail, Notes, Settings and the Tasks app.

Today every app lays out its panes itself, with fixed widths. The drag rules exist (D233, T135) and name this case: each pane keeps its least width, and a sidebar dragged past half of it collapses.

The widths are the app's to keep, in its database (D501), as with a table's columns.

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
