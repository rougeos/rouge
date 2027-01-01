---
id: T2846
title: Menu bar: show plugged-in / charging state in the battery icon
status: in-progress
owner: t2846-plugged
area: kit
created: 2026-12-31
updated: 2026-12-31T02:44Z
waiting: the owner
parent: T193
preview: canvas kit/t2846-plugged: Battery: plugged in
---

## Goal

Owner feedback (2026-12-30):

"We need to show when we're plugging in in the battery icon."

Today on the M1 Air (and desktop menu bar / lock screen), the battery icon does not visibly indicate when AC power is plugged in (charging, or plugged in and not charging / full / held at a charge limit).

Check both:
- Whether the battery icon glyph itself draws a clear charging indicator (e.g. lightning bolt) and plugged-in-not-charging indicator (e.g. plug icon, following classic macOS conventions per D63) in light and dark appearances and across menu bar + lock/sign-in bar.
- Whether the live power source / charging state from the system (UPower / sysfs on Linux and Apple Silicon) is wired cleanly into the menu bar battery icon so plugging and unplugging power updates the icon immediately.

## Thread

- 2026-12-31T02:27Z agent, iteration 1: The battery shows a plug when the computer is plugged in, and the bolt while it charges. Press Open Preview.
  - Before, only the bolt existed: plugged in and full, or held at a limit, looked the same as on battery.
  - Plugged In and Battery at the top try it in the first bar.
  - While the plug is there, the icon does not show how full the battery is. The menu under it does. A plug drawn over the level could not be read at this size.
  - The last large picture shows the other way: the bolt for both, with the level still seen.
  - I looked at it in pictures. That the icon follows the plug at once is being built; it is not in the preview.
  - your turn: Is the plug right? (my pick: yes, since it tells charging and full apart)

## Done when

- [ ] Battery icon clearly shows plugged-in / charging state (charging vs plugged in & full/not charging vs on battery) in light and dark appearances
- [ ] Plugging and unplugging power updates the live menu bar (and lock/sign-in bar) battery icon immediately from system power state
- [ ] Checked on both architectures and visually verified in light/dark at 1x and 2x (and on real hardware)

## Log

- 2026-12-31T02:12Z assigned: t2846-plugged
- 2026-12-31T02:12Z started: Read in the code: why the icon says nothing when the computer is plugged in - the bolt is drawn for "charging" alone; full, and held at a limit, look as on battery. Only the menu under the icon says Power Adapter - whether it is plugged in is worked out from the battery's own state; the power service's word on the adapter is not read, so the icon waits for the battery to notice - to do: a plug sign in the drawing, for the owner's look; the adapter's own word, so that it changes at once; the lock screen the same
- 2026-12-31T02:13Z The M1 laptop's power service does say at once whether an adapter is there, for the computer as a whole and for each USB-C port, by events. So the icon can follow the plug itself. A reading while it is plugged in follows when the computer is plugged in next.
- 2026-12-31T02:16Z started
- 2026-12-31T02:16Z Drawing made (A): a plug inside the battery when on power and not charging or full, the bolt when charging, an entry 'Battery: plugged in' in Desktop/Menu bar. Type check and existing tests pass.
- 2026-12-31T02:20Z Wiring (B) pushed on kit/t2846-wiring, on top of the drawing: the helper reports external power from the line power devices' own Online (not UPower's OnBattery, which waits for the battery's state), the menu bar, lock and Control Center draw it at once; hosted run started. Not yet verified.
- 2026-12-31T02:25Z Drawing ready to look at: 'Battery: plugged in' on kit/t2846-plugged. Seen off screen at 1440 x 900, light and dark, the switch works. The plug cut through the bar is hard to read at 80 to 100%; the plug alone (no level bar) reads well at both scales and is shown beside it.
- 2026-12-31T02:25Z The drawing was looked at by the coordinator, in light and dark, at scale 1 and 2
  - a plug cut out of the level bar cannot be read from 80 percent up, which is the usual case when plugged in: dropped
  - chosen to show the owner: the plug alone in the battery when on power and not charging or full; the level stays in the menu and in the spoken name
  - the bolt for charging stays as it is
- 2026-12-31T02:27Z preview: canvas kit/t2846-plugged: Battery: plugged in
- 2026-12-31T02:27Z The drawing is posted: kit/t2846-plugged at ec6909f802, looked at by the coordinator; after the word it lands together with the wiring (kit/t2846-wiring)
- 2026-12-31T02:42Z Wiring checked on a hosted arm64 runner at d4261ccbaa (and the system helper's whole check at c959e3bb4a, same Rust): menu bar part passed, plug drawn 16 ms after the signal, gone 12 ms after it. Not seen on real hardware or x86_64.
- 2026-12-31T02:44Z The wiring is done on kit/t2846-wiring (d4261ccbaa): the icon follows the plug itself, within one or two frames in the check
  - it reads whether a power adapter is there, not the battery's own word, which comes later
  - green on arm64; left: x86_64, the lock screen and the Control Center by a check, the M1 laptop with the plug in, and with a phone on its port
  - it goes in with the drawing, once the owner has said that the plug is right
