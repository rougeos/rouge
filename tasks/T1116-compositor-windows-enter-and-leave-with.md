---
id: T1116
title: Compositor: windows enter and leave with the standard window animation
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T23:49Z
---

## Goal

A window comes and goes with the standard window animation on our desktop: any app's window, ours or not.

The owner, 2026-12-18, on the page to try such animations (T146): "I want to try something inspired by iOS 27 where we have a subtle 3D effect where the top of the window arrives first."

The owner, 2026-12-23, answering T620: "Just one thing to check: that 3rd party apps that hide their window until the content is ready can still play the standard window entry animation (that we're working on elsewhere) when going from hidden to shown."

The page to try it is in the canvas since T146 and T183, but nothing of it is in the compositor yet, and no task said so. This is that task.

First a design on a page, with the check of T620 in it. The look and its values are settled with the owner in a round before anything is verified.

## Done when

- [ ] Measured with real apps (Electron with a hidden window, GTK, Qt, a browser, an app under XWayland): what the compositor sees when a window goes from hidden to shown, the first time and later, and that each of them can play the animation
- [ ] A page in desktop/compositor/docs/proposals: when a window enters and leaves (opened, shown again, closed by its app, its app gone), what is drawn for a window that is already gone, what the keyboard and the pointer do meanwhile, Reduce Motion, what it costs a frame, and that it never makes a window wait
- [ ] A round with the owner on the look and the values, in the canvas, from the page of T146 and the motion standards of D229
- [ ] Built in the compositor and checked, with each check seen to fail

## Log

- 2026-12-23T23:49Z assigned: t622-window-edge
- 2026-12-23T23:49Z The owner, in chat, 2026-12-23T23:48Z: "I want to work again on window entrance animation. I don't see a blocked task for that. Can we make sure there's one in my inbox? Also, let's update that canvas with the latest changes we've made to the desktop/windows so that it looks up to date."
  - The round comes first: t622-window-edge puts the page in the owner's inbox as it is, then brings its desktop and windows up to date.
  - The compositor's half is t674-canvas-zoom's: every window appears in one place in the compositor, with its first picture already there, also when an app hid its window until it was ready or shows it again (T620's check).
