---
id: T2878
title: Windows: an app's real window comes behind the others after its loading window closed
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:15Z
---

## Goal

Some apps show a small loading window first, close it, and then open their real one. On the test PC with image 34 (desktop 83) the real window of the Minecraft launcher then opens behind a maximized window, without the keyboard. To the person it looks as if nothing had opened; only the Dock shows the app.

Measured on 2026-12-31, started from the launcher, with a maximized window behind (seconds from the start of the measurement):

- 2.6: the launcher closes, no window has the keyboard
- 5.9: the loading window (app name minecraft-launcher) comes, in front, with the keyboard
- 9.6: the keyboard goes back to the maximized window, while the loading window is still listed
- 11.3: the loading window is gone
- 12.0: the real window (app name Minecraft Launcher) comes, without the keyboard and behind

Seen three times out of three. The app is an X11 program, and its two windows have different app names but belong to one start.

## Done when

- [ ] An app that replaces its loading window by its real one within one start has the real window in front with the keyboard, unless the person went to another window meanwhile
- [ ] Checked with the Minecraft launcher on the test PC

## Log

- 2026-12-31T07:09Z assigned: t2878-loading-window
- 2026-12-31T07:11Z started
- 2026-12-31T07:11Z Started. The existing rule for an app's next window should already cover the plain case; measuring what the real launcher sends before changing anything.
- 2026-12-31T07:44Z Measured with the real launcher's download under our compositor and the X11 bridge: two loading windows one after the other, then the real window. On main the real window comes in front. Image 34 builds the compositor from a commit that does not yet hold the 60 s start rule (T2803); checking whether that alone gives the fault.
- 2026-12-31T08:21Z Cause reproduced with the real launcher: it shows two loading windows before its own, and the compositor that image 34 builds (a commit without T2803's start rule) puts the third behind. main already has the rule and puts it in front; no change to the rule.
  - Added the step loading_windows and a unit test (kit/t2878-loading-window, 678039ccc6). On arm64 and x86_64: green; red without the rule's line and on image 34's compositor. Left: try the launcher on the test PC with an image that pins desktop 83 or later.
- 2026-12-31T08:21Z The repair is on main already: the rule of T2803, by which every new window of an app that the person just started takes the keyboard once the loading window before it is gone. Image 34 was built from a compositor that does not hold it.
  - Shown with the real launcher: behind with image 34's compositor, in front with main's.
  - New checks of this case, green on both processors, red with image 34's compositor. They join the 86th build.
  - Open: the launcher on the test PC, with an image that holds the rule.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z The new checks wait for the 86th build. The try with the real launcher on the test PC waits for image 35.
- 2026-12-31T10:15Z OS coordinator, on the test PC with image 35: the repair works. The Minecraft launcher, started from the launcher with a maximized window behind, came five times out of five with its real window in front and with the keyboard.
  - With image 34 the same steps failed three times out of three.
