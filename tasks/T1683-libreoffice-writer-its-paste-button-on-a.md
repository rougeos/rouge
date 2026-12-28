---
id: T1683
title: LibreOffice Writer: its Paste button on a window behind pastes nothing
status: in-progress
owner: t614-notch-title
area: kit
created: 2026-12-26
updated: 2026-12-28T22:36Z
---

## Goal

LibreOffice Writer's window is behind another one. Something new was copied elsewhere. One click on Writer's Paste button brings the window to the front, and nothing is pasted.

Found by the click trials of T781 on 2026-12-26: ten clicks of ten, on `main` as with the new rule for the clipboard, so the rule is not the reason.

- With its window already in front, the button and Control-V are right each time.
- GTK, Chromium and Firefox paste right with the same click.
- Writer sometimes says "Requested clipboard format is not available".

The first step is a trial, not a change: the clipboard handed over before the click ends instead of after it. It is built only if Writer then pastes.

The trial's script is kept by t448-resize-corners.

## Done when

- [x] Known why its Paste button on a window behind pastes nothing, from its own log and the compositor's
- [ ] If the order in which the desktop hands over the clipboard is the reason, a trial shows Writer pasting with the other order, and the rule of T781 (D247) still holds in that order
- [ ] Repaired on main with a check, or written down with its reason

## Log

- 2026-12-28T21:57Z assigned: t614-notch-title
- 2026-12-28T21:57Z started: First why, nothing changed: the trial of T781 again on a hosted runner, with Writer's own log and the compositor's.
- 2026-12-28T22:02Z Read first: the trial's log of 2026-12-26, our compositor's order, and the sources of LibreOffice and GTK 3.
  - By the first click (D213) an app gets the press and the release while its window is behind. The keyboard and the new copy come only after the release. Writer pastes at the release.
  - Half is explained by the source. After a copy of its own, LibreOffice goes on holding what it copied until GTK tells it of the new owner, and that message is queued behind the release. So the button pastes its own old copy, not nothing.
  - Not explained yet: with no copy of its own it asks for the right content, and says that the format is not available.
  - A trial runs on a hosted runner (gh-52394905466, branch kit/t1683-trial, not to land): Writer with a tracer of its clipboard calls, and five orders of the compositor side by side.
- 2026-12-28T22:20Z Known why, from Writer's own trace (gh-52394905466, arm64, a trial): a fault in GTK 3 that our order of the first click brings out each time.
  - Writer pastes at the release. The keyboard and the new copy reach it in the same moment, right after the release (D213).
  - While Writer waits for the list of types, GTK hands it the news that the copy has a new owner. LibreOffice then asks for the list again, inside the first request.
  - GTK 3 answers both requests when the second one is answered, so the first is answered twice (selection_buffer_notify in gdkselection-wayland.c). The answer too many is later taken for the content: Writer reads 0 bytes, 4 of 4 with HTML and 4 of 4 with plain text.
  - After a copy of its own there is no request at all, 5 of 5: LibreOffice still holds its own copy, and pastes that. So the person gets the wrong text there, not nothing.
  - By the order of the compositor, clicks from behind that pasted the new copy: as today 0 of 13; the keyboard and the copy just before the release 0 of 13; the copy alone before the release, or before the press, 0 of 13 each; the keyboard and the copy before the press, as other desktops have it, 13 of 13.
  - In front, by its button and by Control-V, each order pasted 5 of 5.
  - So the clipboard given earlier is not enough. Writer needs the keyboard and some milliseconds before the release. Two more trials run: a tap (press and release at once), and a release held back.
- 2026-12-28T22:36Z Two more trials (gh-52397846288 quiet, gh-52397877441 with every processor busy; arm64). Twelve clicks from behind for each order: seven plain, five after a copy of Writer's own.
  - The keyboard and the copy at the press, as other desktops have it: a click of 60 ms pastes 12 of 12, also on the busy machine. A tap, with press and release at once as our touchpads send it, 0 of 12. So the order of other desktops is no repair for a touchpad.
  - The keyboard and the copy at the release, and the release itself held back: 12 of 12 with 10, 30 and 100 ms. Taps 12 of 12 with 30 and 100 ms. On the busy machine 12 of 12 with 30 and 100 ms.
  - In front, by the button and by Control-V, each order was right.
  - Not repaired elsewhere: the function in GTK 3 is the same on its latest branch, and LibreOffice's part is the same on its master.
  - Not tried: x86_64, the test PC, LibreOffice as a Flatpak, and the other apps with a release held back.
  - Nothing is changed in the desktop. The choice of a repair is with the coordinator.
- 2026-12-28T22:36Z checked: Known why its Paste button on a window behind pastes nothing, from its own log and the compositor's
- 2026-12-28T22:36Z Decided by the coordinator: the release of a first click on a window behind is held back 30 ms, only where the app has not been told yet of what is copied.
  - In the trials the right text was then pasted 12 of 12 times, for clicks and for taps. Without it a tap pasted the old text every time.
  - The other two ways (the keyboard at the press, or leaving it) do not help taps.
