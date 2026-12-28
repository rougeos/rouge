---
id: T2429
title: Desktop: a paste into the launcher's field puts nothing in
status: in-progress
owner: t2060-lists
area: kit
created: 2026-12-28
updated: 2026-12-28T17:23Z
---

## Goal

A person copies a word in an app, opens the launcher and pastes: nothing comes.

Found by T143 on 2026-12-28 in a trace: the keys reach the launcher's field, and the program never asks for what was copied. The same field in a window pastes.

It is likely the same in each field that the desktop draws itself, as the password of a Wi-Fi network, where a paste matters most.

## Done when

- [ ] It is known, with a trace, where a paste into a field of the desktop's own surfaces is lost, and in which of them (launcher, a panel's question, the lock screen's field stays without a paste if it is so on purpose)
- [ ] Control-V and Command-V put in what was copied in an app, and what was copied in the same field, in the launcher's field and in the Wi-Fi password's field
- [ ] A check of each that is red without the repair, on arm64 and x86_64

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
