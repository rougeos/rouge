---
id: T2614
title: Sound: leave out a screen's output while nothing is connected
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:23Z
---

## Goal

On a computer whose speakers and screen sockets are one sound card, a connected screen was missing from the list of outputs. The base repairs that (T2478): all of them are outputs at the same time.

The other side of it: a socket with nothing connected is an output too, so Settings and the sound menu would show up to four screens that are not there. This task leaves those out. The base's part lands together with it.

1. With base/hdmi-choice a PCI card's speakers and every screen socket are outputs at once: up to 3-4 "Screen"/"Screen 2" nodes with nothing connected (laptops with UCM have this today).
2. Where: kit/system/helper/src/sound.rs, `devices` / `sound.devices` (sound menu and Settings read it).
3. A node has `device.id` and `card.profile.device` in its props. The Device object `device.id` has params `EnumRoute`.
4. Routes of the node: those whose `devices` contain `card.profile.device`.
5. Leave the node out when it has routes and every one says `available: "no"`.
6. No routes, "unknown" or "yes": listed (built-in speakers say unknown).
7. Keep it while it is the default (then the person can see where sound goes).
8. The monitor already sends the Device when a plug changes; update the list on it, not only on nodes.
9. Same for inputs. Test: a recorded pw-dump with one screen route "no", then "yes".
10. Nothing else: choosing is `wpctl set-default` as now; no setting is switched.

## Log

- 2026-12-29T12:41Z Taken by Kit. It starts when the move of the desktop's programs (T2570) is on main, since the place of the change moves with it: desktop/system/helper/src/sound.rs.
- 2026-12-29T13:03Z assigned: t2614-empty-outputs
- 2026-12-29T13:04Z started
- 2026-12-29T13:06Z Written at 0f4a417633: the helper keeps each card's routes and leaves out a node whose routes all say no, unless it is the default. Unit tests and stand-in cases for a plug coming and going. Hosted jobs with eight faults: gh-52526986837 (arm64), gh-52527014401 (x86_64).
- 2026-12-29T13:34Z Verified on both processors at 0f4a417633 (gh-52526986837 arm64, gh-52527014401 x86_64): 223 Rust tests pass, sound.py 45 PASS 0 FAIL, 8 of 8 faults seen red. Not verified: a real card's plug (the card's routes in the tests are written by hand). Waits for kit-coordinator to review and land with base/hdmi-choice.
- 2026-12-29T13:38Z Read by the coordinator and accepted; in the 73rd build's branch. An output or input is left out only when its card says of every route that nothing is connected, and never the default one. Both processors green; 8 planted faults seen red. Not seen on a real card yet: the test PC, once an image has it.
- 2026-12-29T13:38Z assigned: kit-coordinator
- 2026-12-29T15:23Z done

## Result

On main with the 73rd build (038043d043). A sound output with nothing plugged in is not offered. Still to be seen on the test computer with a real plug.
