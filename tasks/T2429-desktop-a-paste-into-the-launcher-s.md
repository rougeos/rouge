---
id: T2429
title: Desktop: a paste into the launcher's field puts nothing in
status: done
owner: t2060-lists
area: kit
created: 2026-12-28
updated: 2026-12-28T23:51Z
---

## Goal

A person copies a word in an app, opens the launcher and pastes: nothing comes.

Found by T143 on 2026-12-28 in a trace: the keys reach the launcher's field, and the program never asks for what was copied. The same field in a window pastes.

It is likely the same in each field that the desktop draws itself, as the password of a Wi-Fi network, where a paste matters most.

## Done when

- [x] It is known, with a trace, where a paste into a field of the desktop's own surfaces is lost, and in which of them (launcher, a panel's question, the lock screen's field stays without a paste if it is so on purpose)
- [x] Control-V and Command-V put in what was copied in an app, and what was copied in the same field, in the launcher's field and in the Wi-Fi password's field
- [x] A check of each that is red without the repair, on arm64 and x86_64

## Log

- 2026-12-28T16:22Z started
- 2026-12-28T16:25Z Where the paste is lost: in the renderer (rune-host), not the compositor.
  - Trace (T143, job gh-52334174168): as the panel gets the keyboard it is offered the copy (wl_data_device.data_offer and .selection); Control-V's keys arrive; no wl_data_offer.receive follows, also for the panel's own copy. A write from the panel works.
  - Code at the pin (d4f2f2dd): with no data-control, a read is handed to the data device only through the channel that hold_clipboard(window) links, and that takes a winit window. A program of layer surfaces only has its data device (ensure_clipboard_for_event_loop) and no channel, so send_clipboard says no and nothing is asked.
  - So every field of the shell's surfaces lacks paste. The lock and sign-in screens are the compositor's own field: no program, no paste.
- 2026-12-28T16:26Z Found: the renderer reads what is copied only for windows, and the desktop's panels are none. So no field of the desktop takes a paste, the Wi-Fi password's included. A patch of the renderer is being written for the next move of its pin.
- 2026-12-28T16:31Z Patch written (kit/patches/rune/proposed/clipboard-on-surfaces.patch, bba695344): each shown overlay holds the data device. Checks: paste-surfaces (new), launcher.paste.*, wifi-question *.paste.*. Stock round gh-52337575108, patched round gh-52337585511.
- 2026-12-28T16:50Z First rounds (gh-52337575108, gh-52337585511): with the patch the field took its own copy, not an app's: the data device was made after the surface got the keyboard, and the compositor offers a copy only to devices that exist then. Patch moved to hold it before anything is drawn (b995be897); checks' own faults repaired. Rounds gh-52340896681 (stock), gh-52340909682 (patched).
- 2026-12-28T17:23Z Trace gh-52344159182: with the patch the launcher asks and is sent the copy; the check's app set its copy after the launcher had the keyboard, which the compositor ignores, as it should. Checks repaired (the app pastes first, to show it has copied). Rounds gh-52346751822 (patched), gh-52346766023 (stock) at 94ef01585.
- 2026-12-28T17:56Z Red and green at 94ef01585, arm64: patched gh-52346751822 (paste-surfaces 16/0; launcher paste all green, only T2396's line red), stock gh-52346766023 (8 and 6 paste lines red). Wi-Fi password field check still being made to read the field.
- 2026-12-28T18:41Z Where the key ends in the popover (Wi-Fi password): the field hears the keys and Control-A selects all (typing after it replaces the text, Backspace empties it; pictures of gh-52355397156), Control-V puts nothing in and no clipboard read is asked (trace gh-52358121419). So it is the paste, not the popup's keys.
  - By reading: the renderer's popup host (rune-shell popup/host) has no clipboard at all, while the window's and the overlay's hosts flush their runtime's clipboard requests; so copy and cut there do nothing too, and a popup of a window likely the same (not run). A patch for the next pin.
  - The launcher's field is repaired; the password's is not: Done when 2 and 3 stay open for it.
- 2026-12-28T18:42Z Pin pin-2026-12-28e carries the launcher's patch. Branch on kit/joint-65 (59e0c1a5d): head b00b9967b, proof running: gh-52360674881 arm64, gh-52360697679 x86_64.
- 2026-12-28T19:00Z checked: It is known, with a trace, where a paste into a field of the desktop's own surfaces is lost, and in which of them (launcher, a panel's question, the lock screen's field stays without a paste if it is so on purpose)
- 2026-12-28T19:00Z Proof on the pin, head b00b9967b (on kit/joint-65 59e0c1a5d): paste-surfaces 16/0 and launcher 56/0 on arm64 (gh-52360674881) and x86_64 (gh-52360697679), typecheck clean. Red without the patch: gh-52346766023 (arm64). The popover's field is the next pin's.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Paste works in the launcher's field, through the renderer that this build uses. Left: the field in a popover, as the one for a network's password, where it still does nothing.
- 2026-12-28T19:58Z Popover's clipboard written: fork branch kit/t2429-popup-clipboard (79949ad1, on 6dc0e9b9), kit branch kit/t2429-popup-65 on main with the patch in proposed/ and the checks. Green/red on arm64: gh-52371166536 (28/0, 13/0) and gh-52371177762 (8 and 2 red on the pin). Proof on the new head running.
- 2026-12-28T20:22Z Popover patch proven on main (cddf428b06): paste-surfaces 28/0 and wifi-question 13/0, typecheck clean, arm64 gh-52375585082 and x86_64 gh-52375594843. Red without it on arm64 gh-52371177762. Waits for the coordinator's reading, then the next pin.
- 2026-12-28T21:17Z The paste in a pop-up is on the joint tree of the 66th build (c02d30ecca, pin-2026-12-28f).
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T23:51Z checked: Control-V and Command-V put in what was copied in an app, and what was copied in the same field, in the launcher's field and in the Wi-Fi password's field
- 2026-12-28T23:51Z checked: A check of each that is red without the repair, on arm64 and x86_64
- 2026-12-28T23:51Z Items 2 and 3 on the main of the 66th, renderer pin-2026-12-28f: launcher 56/0, wifi-question 15/0, paste-surfaces 28/0 on arm64 (gh-52408651947) and x86_64 (gh-52408661272); with the renderer's two repairs taken out they fail 6, 2 and 16 lines on arm64 (gh-52408641911) and x86_64 (gh-52403495762).
- 2026-12-28T23:51Z done

## Result

On main with the sixty-sixth build (a936014a4d).

A paste works in the launcher's field and in the question for a network's password, with Control-V and Command-V, for what was copied in an app and in the field itself. Checked on both processors, red without the repair.
