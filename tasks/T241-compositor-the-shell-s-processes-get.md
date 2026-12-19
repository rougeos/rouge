---
id: T241
title: Compositor: the shell's processes get their own connections, and layer-shell only there
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-19T04:45Z
---

## Goal

Brick 3, next stage. The desktop's own pieces (background, menu bar, dock, overlays, notifications, the launcher) are kit apps drawing layer-shell surfaces, in processes separate from the compositor, so that none of them can take the compositor down. An ordinary app must never be able to do the same (the outside review, T239: layer-shell open to every client lets any app cover the screen). The coordinator's design, 2026-12-19: the shell's processes are those the compositor starts itself, each on a connection the compositor creates and hands over as a descriptor (never a path another process could open); layer-shell and any later privileged protocol are offered on those connections only. The compositor restarts a shell process that dies, with a limit, and the desktop stays usable without it.

## Done when

- [ ] The compositor starts the commands it is given as shell processes, each on its own handed-over connection; layer-shell is offered there and nowhere else (the development flag that opened it to all is removed); a headless check shows an ordinary client cannot bind it and a shell process can.
- [ ] A shell process that exits or is killed is started again, at most a few times a minute; the compositor and the other clients are unaffected; a check holds it.
- [ ] A layer surface is laid out as the protocol asks (anchors, exclusive zone, layers under and over windows, keyboard interactivity), windows avoid exclusive zones, checked headless with a test client.
- [ ] On the dev image in a VM: a kit app as the background surface under the canvas's window (with T242), pictures read by the coordinator.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-19T04:45Z started
- 2026-12-19T04:45Z Started by the compositor's agent on kit/t241 with the coordinator's design (in spec 02): shell processes are started by the compositor on connections it hands over; layer-shell only there; restart with a limit.
