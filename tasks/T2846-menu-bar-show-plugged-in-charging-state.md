---
id: T2846
title: Menu bar: show plugged-in / charging state in the battery icon
status: in-progress
owner: t2846-plugged
area: kit
created: 2026-12-31
updated: 2026-12-31T02:20Z
parent: T193
---

## Goal

Owner feedback (2026-12-30):

"We need to show when we're plugging in in the battery icon."

Today on the M1 Air (and desktop menu bar / lock screen), the battery icon does not visibly indicate when AC power is plugged in (charging, or plugged in and not charging / full / held at a charge limit).

Check both:
- Whether the battery icon glyph itself draws a clear charging indicator (e.g. lightning bolt) and plugged-in-not-charging indicator (e.g. plug icon, following classic macOS conventions per D63) in light and dark appearances and across menu bar + lock/sign-in bar.
- Whether the live power source / charging state from the system (UPower / sysfs on Linux and Apple Silicon) is wired cleanly into the menu bar battery icon so plugging and unplugging power updates the icon immediately.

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
