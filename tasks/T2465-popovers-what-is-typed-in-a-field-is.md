---
id: T2465
title: Popovers: what is typed in a field is drawn at once
status: in-progress
owner: t2060-lists
area: kit
created: 2026-12-28
updated: 2026-12-28T20:52Z
---

## Goal

In the headless compositor, pictures of a popover's field were one or more keys behind what had been typed. The tree that a screen reader reads was right.

The field for a network's password is such a field. If a screen shows the same, somebody who types a password sees a dot too few, and the last one only with the next key.

Seen while the clipboard of popovers was repaired (T2429), and not explained. It may be the check's way of taking pictures; then the reason is written here and the task is done.

## Done when

- [ ] It is known, with a trace, what holds back the picture of a popover's field after a key, and whether a person sees it on a screen
- [ ] What is typed in a popover's field is on the screen in the frame after the key, and a check that reads the picture is red when it is not

## Log

- 2026-12-28T20:23Z started
- 2026-12-28T20:24Z Measuring: a key at a time into a field of a window, of a surface and of a popover, with the client's Wayland trace, the compositor's frame count and two pictures after each (gh-52378424735).
- 2026-12-28T20:52Z Found, with a trace.
  - A person sees it: the program commits frame after frame with the old text. It is no artifact of the headless pictures, and no fault of the renderer's popups.
  - The kit's: a field is drawn from its editor as it was when the window's view last ran. A key in a popup changes the editor, but nothing made that view run again, so the popup kept its old picture (an app's own change drew it, one key late).
  - Repair on kit/t2465-popup-typing (popups.rs), with a check of its own that reads the picture (part popup-typing). Runs with and without the repair are going.
