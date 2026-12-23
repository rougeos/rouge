---
id: T620
title: Compositor: other toolkits' windows should not open blank
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T10:39Z
---

## Goal

The owner, 2026-12-22: "I never want to have a window open blank. We need to have UI painted from the first frame. Of course, for 3rd party apps that slightly out of our control. Though Electron on Mac can decide to keep a window hidden until the content is ready. I hope the same thing will be possible for Electron apps on rouge."

Our own framework's half is T590. This task is the other half: what our compositor does and can do for windows that are not ours.

What is known (read in our compositor, not tried with a real app): a window is not shown before its first buffer, with no timeout, so an app that keeps its window unmapped until its content is ready is shown only then.

## Done when

- [ ] Tried on our compositor with real apps: an Electron app that keeps its window hidden until ready-to-show, a GTK 4 app, a Qt 6 app, a Chromium-based browser and an app under XWayland; for each, whether its first shown frame is blank, measured from frames, not by eye
- [ ] A short note: what each toolkit offers an app's author to avoid a blank first frame, and what our compositor could do on its own (for example holding back a first buffer that is one flat color for a few frames), with the cost and the risk of each; nothing built
- [ ] The owner is asked which, if any, the compositor does

## Log

- 2026-12-23T09:55Z assigned: t674-canvas-zoom
- 2026-12-23T09:55Z started
- 2026-12-23T10:02Z The measuring script is written and its one remote job is in line (20261223-100226-f9ac): 18 cases, three starts each, a cold start and a second window.
  - Real apps: Firefox, Chromium, GNOME Text Editor, FeatherPad; small ones of ours for GTK 4, GTK 3, Qt and Electron; X11 through xwayland-satellite if Fedora has it.
  - The note's desk part is being written meanwhile.
- 2026-12-23T10:38Z Measured (run 20261223-100226-f9ac, 18 cases, three starts each, no frame missed before a window's first).
  - Blank first: Firefox (191 ms cold), Chromium (19), its web app (37), GNOME Text Editor (56), Electron shown at once (36). Not blank: GTK 4, GTK 3, Qt, FeatherPad, GTK 3 on X11.
  - Electron hidden until ready-to-show still shows one blank frame, about 18 ms: the event is sent at the page's first layout, before it is drawn.
  - Not proven: that the window stays hidden while a slow page loads. The script has the case; it needs a second short job, which is the coordinator's to allow.
- 2026-12-23T10:39Z The coordinator allows one more remote job (#4944), with three additions: that a hidden window does not exist for the compositor while its slow page loads; whether an app's own sign after drawing gives a first frame with content; and what a hold would cost apps that are one color on purpose (a video player that starts black, an empty terminal).
