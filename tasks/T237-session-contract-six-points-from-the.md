---
id: T237
title: Session contract: six points from the desktop's first run under it
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T05:29Z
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
- 2026-12-19T05:29Z Coordinator: the agent had made no tool call from 03:05 to 05:29 UTC (stalled, with nothing it was waiting on); stopped and resumed with the two messages it had not received. The stall watch had fired at 04:47 and I only sent a message then, which a stalled agent cannot read: next time a task goes stale I look at the agent's last action time first
- 2026-12-19T05:29Z Measured in my Mac VM (run 50425448809, systemd 261.5, port 2293). Point 1 reproduced: anvil killed 03:02:23.167; user manager 'Stopped target' 23.191, 'Reached target' 23.192 while the compositor was in auto-restart until 24.445. Cause (debug log): when the compositor goes failed-before-auto-restart -> auto-restart it counts as entering 'activating', and systemd retroactively starts its Wants= (graphical-session.target/start/fail). Tried: (A) drop-in on the target BindsTo=+After= the compositor: target inactive until ready, but the target's start pulled the compositor's restart at once ('Scheduled restart job immediately on client request', RestartSec skipped). (B) Upholds= on the compositor + that drop-in: same immediate restart (Upholds is started retroactively with mode replace). (C) compositor Upholds=graphical-session.target + Before=, target drop-in Requisite=+After= the compositor, ExecStopPost stopping the target synchronously: holds. Kill at 03:04:49.604: target inactive from stop-post (49.640) until the compositor was ready (50.861 target active, 50.871 compositor active running); RestartSec honoured ('Scheduled restart job, restart counter is at 1'); the PartOf helper stopped and started after the compositor; the third death in the first minute ends the session. Cost: each restart logs one 'Dependency failed' for the target (the retroactive start refused by Requisite), harmless. Point 2 coded and tried: after rouge-session stop the compositor is inactive/success (the wrapper maps anvil's 143 to 0 after a TERM it was sent). Point 3: sockets still left after a stop (wayland-1 and .lock): ExecStopPost cleanup (remove the socket WAYLAND_DISPLAY names unless its lock is held, then unset) written, not yet tried. Point 5: Mac VM's virtio-gpu has a render node (renderD128) even without GL, so the render node is no test; kernel log '[drm] features: -virgl' is: rule in rouge-session (root): screen card's driver virtio_gpu without +virgl, or simpledrm/bochs/qxl/cirrus/vkms/ast/mgag200 -> software, else hardware; --software override; not coded yet. Next: (a) leader stops and resets the unit when it gives up; then the VM loop for 3, 5, (a), (c).
