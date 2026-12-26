---
id: T620
title: Compositor: other toolkits' windows should not open blank
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T23:49Z
---

## Goal

The owner, 2026-12-22: "I never want to have a window open blank. We need to have UI painted from the first frame. Of course, for 3rd party apps that slightly out of our control. Though Electron on Mac can decide to keep a window hidden until the content is ready. I hope the same thing will be possible for Electron apps on rouge."

Our own framework's half is T590. This task is the other half: what our compositor does and can do for windows that are not ours.

What is known (read in our compositor, not tried with a real app): a window is not shown before its first buffer, with no timeout, so an app that keeps its window unmapped until its content is ready is shown only then.

## Choice

Windows of apps that are not ours: should the desktop do something about those that open blank for a moment?

What you hoped for Electron works here: an app can keep its window hidden until its page is ready, and until then our desktop has no window of it at all. One blank frame is left (about 18 ms) when the window has the system's title bar, and none when the app draws its own.

What other apps show when started cold, measured:

- GTK and Qt windows: their content, at once.
- Chromium: an empty page for 19 ms. GNOME's text editor: 56 ms. Firefox: 191 ms. Their toolbars are there from the first frame; only the page below is empty.

These were drawn without a graphics card, so the times will differ on a real machine.

I recommend doing nothing for now. The one thing we could build (option 1) would remove only that last 18 ms frame of an Electron window. It would not help Firefox, Chromium or the text editor, whose toolbars are already drawn, and an app that is one color on purpose, such as a video player starting on black, would open up to 100 ms late each time.

Windows of our own apps never open blank already (D230).

1. Do nothing for now: each app decides what its window first shows
2. Hold a new window back while it is entirely one color, for 100 ms at most (several days of work)
3. Fade these apps' windows in over 100 to 150 ms: it softens the short blanks, not Firefox's, and goes against your rule of no entrance animations by default

Lean: 1

## Answer

- 2026-12-23T23:47Z option 1: Do nothing for now: each app decides what its window first shows; Just one thing to check: that 3rd party apps that hide their window until the content is ready can still play the standard window entry animation (that we're working on elsewhere) when going from hidden to shown.

## Done when

- [x] Tried on our compositor with real apps: an Electron app that keeps its window hidden until ready-to-show, a GTK 4 app, a Qt 6 app, a Chromium-based browser and an app under XWayland; for each, whether its first shown frame is blank, measured from frames, not by eye
- [x] A short note: what each toolkit offers an app's author to avoid a blank first frame, and what our compositor could do on its own (for example holding back a first buffer that is one flat color for a few frames), with the cost and the risk of each; nothing built
- [x] The owner is asked which, if any, the compositor does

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
- 2026-12-23T11:24Z The second job ran (20261223-104001-235a) and ended failed: 24 of its starts gave no window.
  - Proven: while a page takes 1 s, a hidden Electron window does not exist for the compositor; it comes 1 to 3 ms after the app's show().
  - With the system's frame one blank frame is left, about 18 ms; with frame: false none, 6 of 6.
  - Failed, my faults: the page's own sign waited for animation frames, which a hidden window did not get, so those windows never opened (15 starts); the video player lacked a library (9 starts). Both corrected in the script, not run again.
- 2026-12-23T11:24Z checked: Tried on our compositor with real apps: an Electron app that keeps its window hidden until ready-to-show, a GTK 4 app, a Qt 6 app, a Chromium-based browser and an app under XWayland; for each, whether its first shown frame is blank, measured from frames, not by eye
- 2026-12-23T11:24Z checked: A short note: what each toolkit offers an app's author to avoid a blank first frame, and what our compositor could do on its own (for example holding back a first buffer that is one flat color for a few frames), with the cost and the risk of each; nothing built
- 2026-12-23T11:25Z asked: Windows of apps that are not ours: should the desktop do something about those that open blank for a moment? What you hoped for Electron works here: an app can keep its window hidden until its page is ready, and until then our desktop has no window of it at all. One blank frame is left (about 18 ms) when the window has the system's title bar, and none when the app draws its own. What other apps show when started cold, measured: - GTK and Qt windows: their content, at once. - Chromium: an empty page for 19 ms. GNOME's text editor: 56 ms. Firefox: 191 ms. Their toolbars are there from the first frame; only the page below is empty. These were drawn without a graphics card, so the times will differ on a real machine. I recommend doing nothing for now. The one thing we could build (option 1) would remove only that last 18 ms frame of an Electron window. It would not help Firefox, Chromium or the text editor, whose toolbars are already drawn, and an app that is one color on purpose, such as a video player starting on black, would open up to 100 ms late each time. Windows of our own apps never open blank already (D230). (1: Do nothing for now: each app decides what its window first shows; 2: Hold a new window back while it is entirely one color, for 100 ms at most (several days of work); 3: Fade these apps' windows in over 100 to 150 ms: it softens the short blanks, not Firefox's, and goes against your rule of no entrance animations by default)
- 2026-12-23T23:47Z answered: option 1 (Do nothing for now: each app decides what its window first shows); Just one thing to check: that 3rd party apps that hide their window until the content is ready can still play the standard window entry animation (that we're working on elsewhere) when going from hidden to shown.
- 2026-12-23T23:48Z The owner's check, read in the compositor's code on main (nothing run): yes, an app that hides its window until its content is ready can have the standard entry animation.
  - There is no such animation in the compositor yet (its README lists animations under 'Not in it yet'), so this cannot be seen on a screen today.
  - A hidden Electron window does not exist for the compositor until the app's show() (measured earlier in this task). Its first picture then goes through one function, map_if_ready in state.rs, as every new window's does.
  - A window hidden later by taking its picture away, or shown again as a new one, comes back through the same function.
  - Not covered: an app that hides its window by drawing it transparent. For the compositor that window is already open. X11 apps: the compositor does not run them yet.
- 2026-12-23T23:48Z checked: The owner is asked which, if any, the compositor does
- 2026-12-23T23:49Z done

## Result

The owner chose to do nothing for now: each app decides what its window first shows.
Their one check, read in the compositor's code: an app that hides its window until it is ready appears by the same path as every window, with its first picture there, so it can play the entry animation. That holds when a window is hidden and shown again. An app that hides its window by drawing it transparent is already open for the compositor, so its animation would play unseen. X11 apps are not tried yet.
The animation itself, and filming these cases, is T1116.
