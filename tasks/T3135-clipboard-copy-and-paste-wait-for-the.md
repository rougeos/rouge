---
id: T3135
title: Clipboard: copy and paste wait for the app's first window to be drawn
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T03:16Z
parent: T3076
---

## Goal

In an app with two windows, where the second wholly covers the first, a read of the clipboard is answered only when the first window is drawn again.

Seen by the apps' agent in Files under another compositor, where a covered window gets no turn to draw: Paste did nothing until the first window showed. Ours gives a covered window a turn once a second, so there it is a wait, of a second or more for each step of the read.

The cause, from reading: the library asks the clipboard through the app's first window, and the renderer hands over the answer with that window's next frame. Copying from a button takes the same way and did before T3076. Command-V in a text field goes through the window that has the key.

Files' Copy and Paste through the system (kit/files-clipboard) wait for this.

## Done when

- [ ] Copy, reading the clipboard and hearing what it offers go through the app's window that is in front, also when the app's first window is wholly covered, minimized or on another desktop
- [x] A check with two windows, the second covering the first, seen red without the repair
- [x] Paste from the Edit menu, in a text field and in Terminal, is looked at in the same arrangement

## Log

- 2027-01-01T23:02Z Files whose name is not UTF-8 have no Copy yet (the clipboard takes paths as text): known, for later, not part of this
- 2027-01-01T23:05Z started
- 2027-01-01T23:05Z Read the code: copy, reading and the offered kinds are asked through the app's first window, and the renderer answers with that window's next frame. Writing a two-window check (covered, other desktop, closing), to be seen red first.
- 2027-01-01T23:12Z Seen red on a hosted runner (run gh-53213790527): with the first window wholly covered or on another desktop, copy, the offered kinds and a read are never answered. Fix pushed to kit/t3135-front-clipboard; now running it.
- 2027-01-01T23:23Z Correction: the red run gh-53213790527 was not proof. The new check's keys did not say their Control to the virtual keyboard, so the app never heard them (gh-53214520748 read the same with the fix). Check mended; now running it with the fix, without it, and without the ask-again-on-close.
- 2027-01-01T23:52Z Red shown on gh-53217169977: without the repair a read with the first window covered or on another desktop is never answered; without asking again, a read whose window closes is never answered; with both, the four pass. Now: repeats (gh-53218810347) and the kit run 53218791940 on 2fa9375c2a.
- 2027-01-02T00:22Z Code final at 6f955bf9b5. Five two-window checks pass, 20 repeats clean (gh-53220935257); covered and other-desktop red without the repair. Waiting on kit run 53220928513 for the rest.
- 2027-01-02T00:52Z checked: A check with two windows, the second covering the first, seen red without the repair
- 2027-01-02T00:52Z checked: Paste from the Edit menu, in a text field and in Terminal, is looked at in the same arrangement
- 2027-01-02T00:52Z Kit run 53220928513 on 6f955bf9b5 is green, every job read: 0 FAIL, behaviour-1 (the old clipboard checks too) 1161 pass. Paste from the Edit menu and in Terminal, by reading only: both run in the window that holds the field or terminal, so not the same fault; unchanged. Minimized is not checked on its own. Ready to land.
- 2027-01-02T01:35Z On main with Desktop 96 (042263a54c). Apps took its own workaround out of Files' check, and Paste with the first window wholly covered passes on both processors. A minimized window by itself is still to be looked at, on the next image
- 2027-01-02T03:16Z assigned: kit-coordinator
- 2027-01-02T03:16Z Nobody is at work on this now: it is on main, and only the minimized window by itself is left to be looked at, on image 46
