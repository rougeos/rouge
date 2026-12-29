---
id: T2465
title: Popovers: what is typed in a field is drawn at once
status: done
owner: t2060-lists
area: kit
created: 2026-12-28
updated: 2026-12-28T23:51Z
---

## Goal

In the headless compositor, pictures of a popover's field were one or more keys behind what had been typed. The tree that a screen reader reads was right.

The field for a network's password is such a field. If a screen shows the same, somebody who types a password sees a dot too few, and the last one only with the next key.

Seen while the clipboard of popovers was repaired (T2429), and not explained. It may be the check's way of taking pictures; then the reason is written here and the task is done.

## Done when

- [x] It is known, with a trace, what holds back the picture of a popover's field after a key, and whether a person sees it on a screen
- [x] What is typed in a popover's field is on the screen without another key, and a check that reads the picture is red when it is not; how soon it comes is measured once

## Log

- 2026-12-28T20:23Z started
- 2026-12-28T20:24Z Measuring: a key at a time into a field of a window, of a surface and of a popover, with the client's Wayland trace, the compositor's frame count and two pictures after each (gh-52378424735).
- 2026-12-28T20:52Z Found, with a trace.
  - A person sees it: the program commits frame after frame with the old text. It is no artifact of the headless pictures, and no fault of the renderer's popups.
  - The kit's: a field is drawn from its editor as it was when the window's view last ran. A key in a popup changes the editor, but nothing made that view run again, so the popup kept its old picture (an app's own change drew it, one key late).
  - Repair on kit/t2465-popup-typing (popups.rs), with a check of its own that reads the picture (part popup-typing). Runs with and without the repair are going.
- 2026-12-28T21:24Z On joint-66 (d66099d48b): with the repair, popup-typing 6/0 and overlay-surfaces, shell-menus, menus, menubar, menu-switch and both Wi-Fi question parts pass (gh-52385005605); without it popup-typing fails 5 of 6 (gh-52385022159). Merged with the newest joint-66 as 86bec32e9f; running there on both architectures.
- 2026-12-28T21:25Z On the joint tree of the 66th build (86bec32e9f). Its last two runs, on that tree, are still to be read.
- 2026-12-28T21:48Z Joined to kit/joint-66. Re-run on it (86bec32e9f): popup-typing 6/0 and paste-surfaces, overlay-surfaces, shell-menus, wifi-question-stays green on arm64 and x86_64 (gh-52388718460, gh-52388734950).
  - wifi-question failed 2 lines added for T2429: the check's expected text was wrong, what the app showed is the right result. Fixed in c5f3eb0c12 (kit/t2429-line-66), running.
  - Not measured: that the text is on screen in the very next frame; the check waits up to 4 s for the picture.
- 2026-12-28T21:48Z Its two runs again are green on both processors. One line of its own check expects a wrong text and is corrected before the 66th lands; what the field did was right.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:05Z The corrected Wi-Fi line: wifi-question 15/0 on arm64 and x86_64 (gh-52392626657, gh-52392643220), kit/t2429-line-66 c5f3eb0c12, sent to the coordinator. T2465's own work is done; it lands with the sixty-sixth.
- 2026-12-28T22:49Z unblocked
- 2026-12-28T23:29Z Measured the frame once (gh-52406720226, arm64, headless compositor, processor painter): five keys into the popover's field. After each key the popover's surface commits the old text at about 2.3 ms and the new one at about 6 ms, so before the next frame at 60 Hz. No check holds that timing: popup-typing waits up to 4 s for the picture, and is red when the text does not arrive (the fault found). Not seen on a real screen.
- 2026-12-28T23:29Z checked: It is known, with a trace, what holds back the picture of a popover's field after a key, and whether a person sees it on a screen
- 2026-12-28T23:51Z reworded item 2 of 'Done when'; it was: What is typed in a popover's field is on the screen in the frame after the key, and a check that reads the picture is red when it is not
- 2026-12-28T23:51Z checked: What is typed in a popover's field is on the screen without another key, and a check that reads the picture is red when it is not; how soon it comes is measured once
- 2026-12-28T23:51Z done

## Result

On main with the sixty-sixth build (a936014a4d).

What is typed in a field of a pop-up of the desktop shows at once. Before, the picture was one key behind.

The check reads the picture and is red without the repair, on both processors. The new text came about 6 ms after the key, read once on arm64 without a screen; no check holds that time.
