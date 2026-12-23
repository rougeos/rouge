---
id: T868
title: Desktop: an app keeps the screen on while its window is seen, and the menu bar says which
status: queued
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T14:28Z
---

## Goal

An app may keep the screen on while its window can be seen, and the person sees which app does it and can stop it.

The owner, 2026-12-23, on T764: "Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it." (D241)

- **The compositor, first.** The request is offered to every app, sandboxed too. It counts only while the app's window is really on a screen: not covered whole, not minimized, not behind the lock screen.
- **Who.** The session is told the app by the name the system knows it by, never by the app's own word. The person can stop one app's request; it stays stopped until that window is closed or the person allows it again.
- **The menu bar.** A small sign while an app holds the screen on, with the app's name and "Let the screen turn off". A design round with the owner first. It has its place beside the camera and microphone signs (D87).
- **Every way to ask.** A sandboxed app may also ask through the desktop's portal; that way gets the same rule and the same sign.

A closed lid, or choosing Sleep, always wins.

## Done when

- [ ] A covered, minimized or locked-away window does not hold the screen; the checks see each of them, and see the time start again when it is covered
- [ ] The session knows which app holds it, and can stop that app alone
- [ ] The sign in the menu bar, seen by the owner in a design round, then checked
- [ ] The portal's request follows the same rule
- [ ] A browser playing a video, tried on the laptop: the screen stays on, and turns off after the video is stopped or stopped by the person
