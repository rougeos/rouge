---
id: T2261
title: Compositor: a monitor that sleeps while the screen is dark is not taken for an unplugged one
status: in-progress
owner: t2204-when-it-locks
area: kit
created: 2026-12-28
updated: 2026-12-28T04:13Z
blocked: A look on a real monitor that leaves the bus when the screen is dark, on an image with this version: the base's seventeenth. The one on the test computer may not be such a monitor.
parent: T2205
---

## Goal

When nobody uses the computer, the screens go dark (T2205). Some monitors, above all those on DisplayPort, then leave the bus as if somebody had pulled the cable.

The compositor would move their windows to another screen, and the person would come back to a desktop in disorder.

While the screens are dark, a monitor that goes is remembered with its windows. Only when the screens are lit again, and it has not come back within a short time, is it treated as unplugged.

Found by the agent of T2205 when reading; not seen on a real monitor yet.

## Done when

- [x] A monitor that is gone from the bus while the screens are dark, and back within the time agreed, finds every window where it was.
- [x] A monitor that is really unplugged while dark is treated as unplugged once the screens are lit.
- [ ] Both are seen in a check of the compositor, red without the change, and once on a real monitor.

## Log

- 2026-12-28T01:12Z started
- 2026-12-28T01:13Z Read the code; plan sent to kit-coordinator. Branch kit/t2261-monitor-gone-dark, from the forty-seventh.
- 2026-12-28T02:21Z checked: A monitor that is gone from the bus while the screens are dark, and back within the time agreed, finds every window where it was.
- 2026-12-28T02:21Z checked: A monitor that is really unplugged while dark is treated as unplugged once the screens are lit.
- 2026-12-28T02:21Z Handed in: kit/t2261-monitor-gone-dark at 60bb1c5e8, main merged.
  - Desktop workflow 52206687271: 8 of 8 parts on arm64 and on x86_64.
  - The new step screen_held: 8 cases. Faults put back: nothing held, no time after the lighting, never given up, the opening lock ending nothing, a screen always held; each red.
  - Items 1 and 2 ticked from the headless check. 3 waits for a real monitor: what udev itself says and does is not reached by the check.
  - Not covered: the same monitor back under another connector number counts as unplugged and plugged.
- 2026-12-28T02:42Z Read and accepted by the coordinator. It goes into the next small landing. Open: a real monitor.
- 2026-12-28T02:56Z checked: A monitor that is gone from the bus while the screens are dark, and back within the time agreed, finds every window where it was.
- 2026-12-28T04:13Z On main (daccc5323), with its check on both processor types. Left: item 3's look at a real monitor that leaves when it is dark.
- 2026-12-28T04:13Z blocked: A look on a real monitor that leaves the bus when the screen is dark, on an image with this version: the base's seventeenth. The one on the test computer may not be such a monitor.
