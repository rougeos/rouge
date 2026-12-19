---
id: T237
title: Session contract: six points from the desktop's first run under it
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T04:48Z
---

## Goal

The session contract (spec 34) and its units are right on the six points the desktop's first run under it found, so that the desktop's own compositor builds against a contract that says what happens

## Done when

- [ ] After the compositor dies, graphical-session.target is not active until a compositor is ready again (seen: reached again 2 ms after the stop, 1.4 s before a compositor ran), and what was stopped with it is said plainly
- [ ] A normal stop leaves the compositor unit inactive, not failed, and the contract says which exit a compositor must give on SIGTERM; the dead socket and its lock are removed by a named party after a stop and after a kill
- [ ] The session tool chooses software rendering itself where the device has no usable GL, so no option is needed in a VM
- [ ] Spec 34 says what clients get across a compositor restart (nothing: they exit, restarting them is the desktop's), and that the unprivileged-mode message under logind is expected
- [ ] Proven in the Mac VM loop and by the session tests in one base run; read by the coordinator, merged, the desktop's coordinator told

## Log

- 2026-12-19T02:51Z started
- 2026-12-19T02:51Z started
- 2026-12-19T03:05Z Four more points from the desktop's own compositor under the session, passed to the agent: (a) a compositor that fails before ready on its first start leaves the unit restarting in a session the leader has already ended: taken as a fault, with a test; (b) which lines of the unit are the contract and which the TEST wrapper's; (c) root cannot read a user's unit with systemctl -M user@ --user cat on the image; (d) Smithay's failed restore of the display state at stop, a note for spec 35
- 2026-12-19T04:48Z Coordinator: the stall watch fired (no entry from the agent in 100 minutes). Asked the agent for what it has measured and where it stands; told it not to push before main's arm64 cache entry is back (T228), and to keep to the VM loop meanwhile
