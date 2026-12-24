---
id: T1139
title: Captures: a window that stays out of recordings, screenshots and kept pictures
status: queued
owner: t448-resize-corners
area: kit
created: 2026-12-24
updated: 2026-12-24T00:44Z
parent: T426
---

## Goal

The owner, 2026-12-24, on the pictures kept of windows for a restart (T426): "For private windows: is there a mechanism on linux to exclude some surfaces from screenshots like it exists on mac? Let's do some research on that."

First reading, 2026-12-24 (public pages; what was not read is said):

- **Linux has no agreed way for an app to ask.** A Wayland proposal exists (`ext-surface-capture-control`, wayland-protocols merge request 450) and two projects describe it as not merged. The proposal itself was not read: its site turns automated readers away.
- **KDE** has a mark on a window since Plasma 6.6. The person sets it from the title bar's menu; a window rule came later. The window is left out of the recording.
- **niri** has a rule in its settings file: a black rectangle in recordings only, or in every capture. Its own interactive screenshot still shows the window.
- **Hyprland** has a similar rule, which draws black rectangles.
- **GNOME** has nothing, by what others' pages say.
- **macOS** had `sharingType = .none`. Apple's page now calls it "a legacy constant that macOS no longer uses", and an Electron maintainer says the newer capture interface ignores it on purpose.
- **Windows** has one that works: the window does not appear in a capture at all.
- **Electron**'s call for it covers macOS and Windows, not Linux.
- **Browsers:** no page was found that says a browser marks its private windows on any desktop system.

So another maker's app cannot tell us today that a window is private. Our own apps can, with a word of ours; T426's page already plans it.

What is wanted: one word, "not in captures", heeded by recordings, screen sharing, screenshots and the pictures kept for a restart, and the ways a window gets it.

## Done when

- [ ] Measured on our compositor: what a private window of Firefox and of Chromium says of itself (app id, title, any other word) against an ordinary one, from its first frame, in a second language too; and whether each comes back when the browser is started again
- [ ] A page of at most two screens: who can set the mark (our apps, other makers' apps, the person), what a capture shows in the window's place, what the person's own screenshot does, and how the public proposal would fit once it is agreed
- [ ] The owner has chosen, and T426's page and T065 say the same
