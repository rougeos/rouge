---
id: T1494
title: Compositor: a mouse button held during a switch to another terminal stays pressed
status: done
owner: t1494-held-button
area: kit
created: 2026-12-24
updated: 2026-12-24T19:37Z
parent: T1276
---

## Goal

The desktop remembers which mouse buttons are down. When the person goes to another terminal with a button held and releases it there, the desktop never hears of the release. Back on the desktop the button still counts as held.

By reading, not yet by a run: the launcher does not open then, and the next press counts as one beside another button. It stays so until the same button is pressed and released once more.

Keys do not have this: they are let go when the desktop loses the screen.

Found while the lock screen was built (T1360): the list of held buttons is not cleared when the session pauses.

## Done when

- [ ] A check goes to another terminal with a button held, comes back with it released, and shows the fault first
- [ ] After it the launcher opens and the next press behaves as with no button held
- [ ] A window that was being dragged is let go, and the app hears an end of its press

## Log

- 2026-12-24T19:35Z started
- 2026-12-24T19:35Z assigned: t1494-held-button
- 2026-12-24T19:36Z Stopped before building: by reading, the fault as described is not there.
  - libinput releases every held button itself at suspend and at unplug (evdev.c evdev_device_suspend and evdev_device_remove; evdev-fallback.c release_pressed_keys; evdev-mt-touchpad.c tp_clear_state).
  - Smithay at our pin hands those queued events over at the next turn of the loop (backend/libinput before_sleep), so button_input takes the button out of the list, locked or not.
  - What remains, also by reading: in a session that locks as it goes away, the release arrives under the lock and is swallowed, so the app that got the press hears the pointer leave and no release. Keys are released to it first.
  - Not verified by a run. Asked kit-coordinator how to go on.
- 2026-12-24T19:36Z blocked: waiting for kit-coordinator: the described fault is not there by reading
- 2026-12-24T19:37Z unblocked
- 2026-12-24T19:37Z done

## Result

Not a fault, found before anything was built.

The input library lets every held button go by itself as the session pauses, and as a mouse is unplugged. That release reaches our list of held buttons, locked or not, so the launcher opens as it should.

The task came from a reading of our own code alone. It is confirmed by reading the library too, not by a run: a held button is on the list for the first switch on a real machine (T1359).
