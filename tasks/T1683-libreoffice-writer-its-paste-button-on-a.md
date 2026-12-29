---
id: T1683
title: LibreOffice Writer: its Paste button on a window behind pastes nothing
status: done
owner: t614-notch-title
area: kit
created: 2026-12-26
updated: 2026-12-29T03:19Z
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
- [x] If the order in which the desktop hands over the clipboard is the reason, a trial shows Writer pasting with the other order, and the rule of T781 (D247) still holds in that order
- [x] Repaired on main with a check, or written down with its reason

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
- 2026-12-28T22:52Z The coordinator chose the held release (2026-12-28): the keyboard and the copy come as the hand lets go, and the release 30 ms after them.
  - A third trial (gh-52400668683): an app that was told of the copy before fails too, 0 of 7, as it is offered the copy again each time it gets the keyboard. With the release held back 7 of 7, and taps 7 of 7.
  - So the condition that I build is another one than first thought: an app that draws with GTK 3, and a copy that comes from another app. Every other app gets its release at once, as today. The coordinator knows.
- 2026-12-28T23:01Z The held release is written, on `kit/t1683-paste` (from `kit/joint-67`); its hosted check is running.
  - An app on GTK 3 whose window is behind, and who does not know yet of another app's copy, gets the keyboard and the copy as the hand lets go, and the release 30 ms later. Every other app has the release at once, as today.
- 2026-12-28T23:10Z First hosted check of the held release (gh-52404352372, arm64):
  - The unit tests (629) and clippy are green, and so are the steps `first_click` (61), `pasted` (D247's, 57) and `toolkits` (157), on both renderers.
  - The new step `first_click_paste`: 66 lines green, 4 red, two on each renderer. Both were the check asking for too much, and are corrected: the stand-in is offered the copy once more for a drag, and a session that goes behind keeps its keyboard where there is no card.
  - Now running: the step again, each condition taken out one at a time, and the trial with Writer, GTK 3, GTK 4, Qt, Chromium, Firefox and Electron, clicks and taps.
- 2026-12-28T23:21Z The trial with the real apps and the held release (gh-52405661073, arm64): one press on the Paste button of a window behind, right after a new copy in another app.
  - LibreOffice Writer 26.2.7: the new text in 14 of 14 clicks and 14 of 14 taps, also after a copy of its own and when it had been told of the copy before. It was 0 of 27.
  - GTK 3, GTK 4, Qt, Chromium, Firefox, Electron: 10 of 10 clicks and 10 of 10 taps each.
  - Firefox is known as Firefox, not as GTK 3: it has the release at once, and pastes the right text.
  - (The job ends in exit 1 for its last command alone, a count of refusals that found none.)
- 2026-12-28T23:31Z The new step, `first_click_paste`: 71 lines green on both renderers (gh-52405686625, gh-52405712224).
  - Each of its conditions taken out, one at a time, 17 of them: each turns its own line red. Among them: a key, a button, a scroll, a pinch, the pointer leaving, the lock, a menu, a drag and a move no longer send the release first; its time that of the sending; every toolkit waiting.
  - One line is not made red so, since nothing of this change is in it: a drag begun while the button is down starts at once, as before.
  - `kit/joint-67` as it is now is joined into the branch (head `434b70a20e`; one conflict, two fields side by side). Running on that head: the compositor's build, unit tests, clippy and 15 steps, and the framework's seven parts that run under the compositor.
- 2026-12-28T23:47Z On the head with `kit/joint-67` (`434b70a20e`, gh-52408990790): 15 of the compositor's steps, 632 unit tests and clippy are green.
  - `kit/joint-68` is joined (head `74eadb8117`, no conflict; nothing of it is in the button's or the pointer's way). Running on that head: the build, the unit tests, clippy and the steps `first_click_paste`, `first_click`, `pasted` and `toolkits` (gh-52411285255). The framework's seven parts are still running on the head before.
- 2026-12-28T23:59Z On the head with `kit/joint-68` (`74eadb8117`, gh-52411285255): the build, 649 unit tests, clippy and the steps `first_click_paste` (71), `first_click` (61), `pasted` (57) and `toolkits` (157) are green.
  - On the head before it (gh-52408999796): the framework's seven parts that run under the compositor are green. One line of them, `column.keep-awake`, was not judged: my job had no client of the check beside the compositor.
  - A gap of mine, being closed: D247's step ran with stand-ins of no known toolkit, so not in the held order. It runs again with all of them known as GTK 3, and the new step has a line for it (head `68c4320e14`, gh-52412925263).
- 2026-12-29T00:07Z D247's rule holds in the held order (head `68c4320e14`, gh-52412925263, arm64): its whole step is green with every stand-in known as an app on GTK 3, on both renderers. The new step has a line for it too: an app that asks before the release is given the copy, since the click is a press in it.
  - The same head: 649 unit tests, clippy, and the steps `first_click_paste`, `first_click` and `pasted` are green. x86_64 is running (gh-52413863801).
  - A correction of my counts above: each was one too high, as it had the step's closing line in it. The steps have 72 lines (36 on each renderer), 60 and 56.
- 2026-12-29T00:07Z checked: If the order in which the desktop hands over the clipboard is the reason, a trial shows Writer pasting with the other order, and the rule of T781 (D247) still holds in that order
- 2026-12-29T00:15Z Handed in for the 68th: `kit/t1683-paste`, head `68c4320e14`, on `kit/joint-68`.
  - x86_64 is green on it too (gh-52413863801): 649 unit tests, clippy and the steps `first_click_paste`, `first_click`, `pasted` and `toolkits`.
  - Not tried: LibreOffice as a Flatpak, a real mouse or touchpad on the test PC, the real apps on x86_64. Not in a check: a session that is paused on a real card sends the release first.
- 2026-12-29T00:19Z In the 68th joint tree. The exception in the order is written into D213's record.
- 2026-12-29T01:59Z blocked: Its last item is in the desktop's 68th build and is ticked when that is on main.
- 2026-12-29T03:19Z checked: Repaired on main with a check, or written down with its reason
- 2026-12-29T03:19Z done

## Result

Paste works in LibreOffice's window from behind, with a check.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
