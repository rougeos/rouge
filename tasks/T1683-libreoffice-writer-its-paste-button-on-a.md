---
id: T1683
title: LibreOffice Writer: its Paste button on a window behind pastes nothing
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:15Z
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

- [ ] Known why its Paste button on a window behind pastes nothing, from its own log and the compositor's
- [ ] If the order in which the desktop hands over the clipboard is the reason, a trial shows Writer pasting with the other order, and the rule of T781 (D247) still holds in that order
- [ ] Repaired on main with a check, or written down with its reason
