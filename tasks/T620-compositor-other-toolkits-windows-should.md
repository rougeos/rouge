---
id: T620
title: Compositor: other toolkits' windows should not open blank
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T05:18Z
---

## Goal

The owner, 2026-12-22: "I never want to have a window open blank. We need to have UI painted from the first frame. Of course, for 3rd party apps that slightly out of our control. Though Electron on Mac can decide to keep a window hidden until the content is ready. I hope the same thing will be possible for Electron apps on rouge."

Our own framework's half is T590. This task is the other half: what our compositor does and can do for windows that are not ours.

What is known (read in our compositor, not tried with a real app): a window is not shown before its first buffer, with no timeout, so an app that keeps its window unmapped until its content is ready is shown only then.

## Done when

- [ ] Tried on our compositor with real apps: an Electron app that keeps its window hidden until ready-to-show, a GTK 4 app, a Qt 6 app, a Chromium-based browser and an app under XWayland; for each, whether its first shown frame is blank, measured from frames, not by eye
- [ ] A short note: what each toolkit offers an app's author to avoid a blank first frame, and what our compositor could do on its own (for example holding back a first buffer that is one flat color for a few frames), with the cost and the risk of each; nothing built
- [ ] The owner is asked which, if any, the compositor does
