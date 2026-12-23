---
id: D230
title: No window of ours opens blank; until an app has content, nothing is shown, however long
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - kit/docs/proposals/first-content.md
---

# D230: No window of ours opens blank

A window of an app built on our framework is first shown with its content drawn. Until the app has drawn something, no window is shown, however long that takes. An app that is starting, or does not respond, is to be shown by the dock and the menu bar instead.

**Status:** decided on 2026-12-23 by the owner, answering task T590. The part that waits for content is built and being checked. The part in the dock and the menu bar is not built (T662).

## Context

An app's window used to be shown empty, with its content one frame later. Measured in the file manager on 2026-12-23, on Linux under a compositor that paints on the processor: the first frame held an empty list in 11 of 12 starts, and the rows came 44 to 46 ms later (median). A window that flashes empty reads as slower than one that appears complete.

The owner set the rule on 2026-12-22: "I never want to have a window open blank. We need to have UI painted from the first frame. Of course, for 3rd party apps that slightly out of our control. Though Electron on Mac can decide to keep a window hidden until the content is ready. I hope the same thing will be possible for Electron apps on rouge."

One case was left: an app that hangs or fails before it has drawn anything. The coordinator's first design showed the empty window after 1 second, so that the person would see that something had opened and could close it. That is a blank window, so the case was put to the owner.

## Options considered

- **Show nothing until there is content, however long.** The rule kept whole. A start that hangs is invisible until something else shows it.
- **After 1 second, show the window's frame**, its material and its close button, drawn by the framework with no content of the app's. Not white, and it can be closed; more to build.
- **After 1 second, show the empty window**, as before: the one case where a blank window is allowed.

## Decision and reasons

The owner chose the first, which was also the coordinator's lean, and added: "You're right that we need a mechanism to show an app that hangs in the dock."

The reason is the owner's rule of the day before, kept with no exception. A hung start is a real case, and it is answered where the person looks for running apps, not by a window that says nothing.

## What it costs

- Until the dock and the menu bar show it, an app that hangs at its start shows nothing at all. The app's log says at 1 second that its window is still held.
- An app that reads its content after its first drawing says so (`<Window isLoading>`). It is then held for at most 150 ms more, and after that it is shown with its loading state, which must draw what is already known (a title, a sidebar, a placeholder) and never an empty window. That limit is the coordinator's.
- Holding the first frame needed a change to our fork of the renderer.

## What it does not decide

- Apps that are not built on our framework. A window appears when its app first draws, which is the app's to choose; what an Electron app does on our desktop is still to be tried.
- What the dock and the menu bar show for an app that is starting or does not respond, and when (T662).

## Links

- Tasks T590 (the work, its measurements and the question) and T662 (the dock and the menu bar).
- `kit/docs/proposals/first-content.md`: the design. It comes to the repository with the work itself.
