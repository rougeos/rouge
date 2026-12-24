---
id: T1139
title: Captures: a window that stays out of recordings, screenshots and kept pictures
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-24
updated: 2026-12-24T01:14Z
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

- [x] Measured on our compositor: what a private window of Firefox and of Chromium says of itself (app id, title, any other word) against an ordinary one, from its first frame, in a second language too; and whether each comes back when the browser is started again
- [ ] A page of at most two screens: who can set the mark (our apps, other makers' apps, the person), what a capture shows in the window's place, what the person's own screenshot does, and how the public proposal would fit once it is agreed
- [ ] The owner has chosen, and T426's page and T065 say the same

## Log

- 2026-12-24T01:14Z started
- 2026-12-24T01:14Z Measured on our compositor, in the Linux machine: Firefox 162 and Chromium 159, an ordinary and a private window of each, in English and in German.
  - The app id is the same for both kinds of window: firefox, and chromium-browser. Neither browser sends any other word.
  - Firefox says it in the title only, and late:
  - Its first title is "Mozilla Firefox", as for an ordinary window, and the first picture comes with it.
  - Then the title becomes "Mozilla Firefox Private Browsing", and with a page "A page — Mozilla Firefox Private Browsing". In German it is "Mozilla Firefox Privater Modus".
  - Chromium does not say it once a page is open:
  - An empty private window is titled "New Incognito Tab - Chromium", in German "Neuer Inkognitotab - Chromium".
  - With a page it is "A page - Chromium", exactly as in an ordinary window. Nothing then tells the two apart.
  - So a rule by title would need a list of words for each language for Firefox, would miss the first picture, and would miss nearly every private window of Chromium.
  - Neither brings a private window back. After an ordinary quit, only the ordinary window returned, with its page. After the browser was killed, Firefox again brought back the ordinary one, and Chromium opened a new empty window.
  - Not looked at: an icon. Chromium can send one where the desktop takes them; ours does not offer that word yet, and nobody has seen whether a private window's would differ.
- 2026-12-24T01:14Z checked: Measured on our compositor: what a private window of Firefox and of Chromium says of itself (app id, title, any other word) against an ordinary one, from its first frame, in a second language too; and whether each comes back when the browser is started again
- 2026-12-24T01:14Z One word more exactly: Firefox was quit from the keyboard. Chromium did not take the quit keys in the trial, so it was ended by the signal a program gets at a logout, and started again.
