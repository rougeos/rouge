---
id: T2521
title: The bus: one way to read its messages for the portal and the shell's helper, measured before they are kept
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:39Z
parent: T109
---

## Goal

The portal's service and the shell's helper read the session's bus in one way.

The portal measures each message before it keeps it (`desktop/portal/src/bus.rs`, T109). That reading becomes a small crate of its own, and the shell's helper (`kit-system`) uses it too: for media players, status icons and all else that it hears from the bus.

After the sixty-ninth joint branch.

## Done when

- [ ] What reads the session's bus by its own connection is one small crate, which the portal and the shell's helper both use.
- [ ] The size of a message is known before the message is kept, and one over the limit is passed over; a test holds it and was seen to fail.
- [ ] Media controls, status icons and notices work as before, with their own checks green.
- [ ] The memory of the helper at rest is no more than before, measured.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-29T04:19Z assigned: t2315-between-people
- 2026-12-29T04:19Z started
- 2026-12-29T04:23Z Read, nothing built yet. What reads the session's bus today and a proposal for the crate's place are handed to the coordinator; a fresh agent builds it.
- 2026-12-29T04:24Z assigned: kit-coordinator
- 2026-12-29T04:24Z Waits for a fresh agent: what is known so far is written down, and the work goes on with one piece at a time.
- 2026-12-29T04:25Z assigned: t2521-bus
- 2026-12-29T04:25Z The place is agreed by the coordinator: os/bus, beside os/peer and os/who, used by path from the portal and from the shell's helper.
- 2026-12-29T04:29Z Built on kit/t2521-bus (d5d65c5de0): os/bus, the portal and the helper's players and status icons on it. A hosted job and a desktop run are checking it.
- 2026-12-29T05:46Z Checked on kit/t2521-bus at 17c0ece7b1: hosted jobs gh-52449082264 and gh-52453423690 (players, status icons, menus green; faults seen red), desktop run 52456221632 green. Memory of the helper at rest is no more than before. Ready for the coordinator; lines for os/elements are in the agent's report.
- 2026-12-29T05:48Z Read and joined into kit/joint-70: os/bus, used by the portal, the notices' service, the players and the status icons. The desktop's checks were green at its head (613 of the portal's).
  - Left for later: the menus' reader on the same crate.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-30T05:39Z On main with the 70th build, but not finished: the program that reads the apps' menus still opens a connection of its own to the session's bus. That is the next step here. The memory at rest needs its figure in this log too.
