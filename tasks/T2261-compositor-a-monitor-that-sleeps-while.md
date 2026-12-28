---
id: T2261
title: Compositor: a monitor that sleeps while the screen is dark is not taken for an unplugged one
status: in-progress
owner: t2204-when-it-locks
area: kit
created: 2026-12-28
updated: 2026-12-28T01:13Z
parent: T2205
---

## Goal

When nobody uses the computer, the screens go dark (T2205). Some monitors, above all those on DisplayPort, then leave the bus as if somebody had pulled the cable.

The compositor would move their windows to another screen, and the person would come back to a desktop in disorder.

While the screens are dark, a monitor that goes is remembered with its windows. Only when the screens are lit again, and it has not come back within a short time, is it treated as unplugged.

Found by the agent of T2205 when reading; not seen on a real monitor yet.

## Done when

- [ ] A monitor that is gone from the bus while the screens are dark, and back within the time agreed, finds every window where it was.
- [ ] A monitor that is really unplugged while dark is treated as unplugged once the screens are lit.
- [ ] Both are seen in a check of the compositor, red without the change, and once on a real monitor.

## Log

- 2026-12-28T01:12Z started
- 2026-12-28T01:13Z Read the code; plan sent to kit-coordinator. Branch kit/t2261-monitor-gone-dark, from the forty-seventh.
