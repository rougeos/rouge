---
id: T3135
title: Clipboard: copy and paste wait for the app's first window to be drawn
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:02Z
parent: T3076
---

## Goal

In an app with two windows, where the second wholly covers the first, a read of the clipboard is answered only when the first window is drawn again.

Seen by the apps' agent in Files under another compositor, where a covered window gets no turn to draw: Paste did nothing until the first window showed. Ours gives a covered window a turn once a second, so there it is a wait, of a second or more for each step of the read.

The cause, from reading: the library asks the clipboard through the app's first window, and the renderer hands over the answer with that window's next frame. Copying from a button takes the same way and did before T3076. Command-V in a text field goes through the window that has the key.

Files' Copy and Paste through the system (kit/files-clipboard) wait for this.

## Done when

- [ ] Copy, reading the clipboard and hearing what it offers go through the app's window that is in front, also when the app's first window is wholly covered, minimized or on another desktop
- [ ] A check with two windows, the second covering the first, seen red without the repair
- [ ] Paste from the Edit menu, in a text field and in Terminal, is looked at in the same arrangement

## Log

- 2027-01-01T23:02Z Files whose name is not UTF-8 have no Copy yet (the clipboard takes paths as text): known, for later, not part of this
