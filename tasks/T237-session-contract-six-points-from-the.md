---
id: T237
title: Session contract: six points from the desktop's first run under it
status: done
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T09:14Z
---

## Goal

The session contract (spec 34) and its units are right on the six points the desktop's first run under it found, so that the desktop's own compositor builds against a contract that says what happens

## Done when

- [x] After the compositor dies, graphical-session.target is not active until a compositor is ready again (seen: reached again 2 ms after the stop, 1.4 s before a compositor ran), and what was stopped with it is said plainly
- [x] A normal stop leaves the compositor unit inactive, not failed, and the contract says which exit a compositor must give on SIGTERM;
  - the dead socket and its lock are removed by a named party after a stop and after a kill
- [x] The session tool chooses software rendering itself where the device has no usable GL, so no option is needed in a VM
- [x] Spec 34 says what clients get across a compositor restart (nothing: they exit, restarting them is the desktop's), and that the unprivileged-mode message under logind is expected
- [x] Proven in the Mac VM loop and by the session tests in one base run; read by the coordinator, merged, the desktop's coordinator told

## Log

- 2026-12-19T02:51Z started
- 2026-12-19T02:51Z started
- 2026-12-19T03:05Z Four more points from the desktop's own compositor under the session, passed to the agent: (a) a compositor that fails before ready on its first start leaves the unit restarting in a session the leader has already ended: taken as a fault, with a test;
  - (b) which lines of the unit are the contract and which the TEST wrapper's;
  - (c) root cannot read a user's unit with systemctl -M user@ --user cat on the image;
  - (d) Smithay's failed restore of the display state at stop, a note for spec 35
- 2026-12-19T04:48Z Coordinator: the stall watch fired (no entry from the agent in 100 minutes).
  - Asked the agent for what it has measured and where it stands; told it not to push before main's arm64 cache entry is back (T228), and to keep to the VM loop meanwhile
- 2026-12-19T05:29Z Coordinator: the agent had made no tool call from 03:05 to 05:29 UTC (stalled, with nothing it was waiting on); stopped and resumed with the two messages it had not received.
  - The stall watch had fired at 04:47 and I only sent a message then, which a stalled agent cannot read: next time a task goes stale I look at the agent's last action time first
- 2026-12-19T05:29Z Measured in my Mac VM (run 50425448809, systemd 261.5, port 2293).
  - Point 1 reproduced: anvil killed 03:02:23.167; user manager 'Stopped target' 23.191, 'Reached target' 23.192 while the compositor was in auto-restart until 24.445.
  - Cause (debug log): when the compositor goes failed-before-auto-restart -> auto-restart it counts as entering 'activating', and systemd retroactively starts its Wants= (graphical-session.target/start/fail).
  - Tried: (A) drop-in on the target BindsTo=+After= the compositor: target inactive until ready, but the target's start pulled the compositor's restart at once ('Scheduled restart job immediately on client request', RestartSec skipped).
  - (B) Upholds= on the compositor + that drop-in: same immediate restart (Upholds is started retroactively with mode replace).
  - (C) compositor Upholds=graphical-session.target + Before=, target drop-in Requisite=+After= the compositor, ExecStopPost stopping the target synchronously: holds.
  - Kill at 03:04:49.604: target inactive from stop-post (49.640) until the compositor was ready (50.861 target active, 50.871 compositor active running);
  - RestartSec honoured ('Scheduled restart job, restart counter is at 1'); the PartOf helper stopped and started after the compositor;
  - the third death in the first minute ends the session. Cost: each restart logs one 'Dependency failed' for the target (the retroactive start refused by Requisite), harmless.
  - Point 2 coded and tried: after rouge-session stop the compositor is inactive/success (the wrapper maps anvil's 143 to 0 after a TERM it was sent).
  - Point 3: sockets still left after a stop (wayland-1 and .lock): ExecStopPost cleanup (remove the socket WAYLAND_DISPLAY names unless its lock is held, then unset) written, not yet tried.
  - Point 5: Mac VM's virtio-gpu has a render node (renderD128) even without GL, so the render node is no test;
  - kernel log '[drm] features: -virgl' is: rule in rouge-session (root): screen card's driver virtio_gpu without +virgl, or simpledrm/bochs/qxl/cirrus/vkms/ast/mgag200 -> software, else hardware;
  - --software override; not coded yet. Next: (a) leader stops and resets the unit when it gives up; then the VM loop for 3, 5, (a), (c).
- 2026-12-19T07:15Z Coordinator: the agent stalled a second time (its last action at 05:30 UTC, one edit after being resumed; found at 07:14 when the stall watch fired, by reading its last action time).
  - Its measurements are in the entry above and its changes in the worktree.
  - Stopped it for good and started a fresh agent with a complete brief built on those measurements (form C for the target, the ten points, the test changes, one base run).
  - Lost to the two stalls: about four hours on this task
- 2026-12-19T07:15Z Taken over by a new agent. Worktree merged with origin/main (clean); the wrapper's 143->0 change committed.
  - VM's /run/systemd/user holds form C as measured; tree does not yet: implementing it, the socket cleanup, the leader's give-up, and the software choice now
- 2026-12-19T07:19Z VM loop on the tree's files (run 50425448809 image, systemd 261.5). Point 1 (form C in the tree, drop-in shipped as graphical-session.target.d/50-rouge-compositor.conf): kill 07:18:07.252;
  - compositor deactivating/stop-post with target still active until 07:18:07.298 (the stop-post window, ~45 ms), then target inactive through auto-restart and start, active again at 08.519 with the compositor active/running;
  - 538 samples, none with the target active while the compositor was activating. Point 2: after rouge-session stop, compositor inactive/success.
  - Point 3: after a kill, ExecStopPost (compositor-stopped) removed the dead wayland-1 and its lock, the restarted anvil's wayland-1 was kept; after a stop, no socket and no WAYLAND_DISPLAY;
  - after the start limit, no socket.
  - Point 5: no option given, rouge-session chose software (card0 virtio_gpu, virtio feature bit 0 VIRGL off, read from sysfs). (a):
  - first start fails before ready -> wrapper ran once, leader logged and exited 1, unit inactive/dead with NRestarts 0 five seconds later, rouge-session start exit 1. Failure on later restarts:
  - restarts 1 and 2 failed before ready, start limit, leader ended the session (exit 1), unit failed.
- 2026-12-19T07:26Z G5's new checks run as shell snippets in the VM with the test's own quoting:
  - (d) the sampled kill (target read before and after the compositor, active only if both say so, to avoid two races of a few ms seen at each edge) passes 5 of 5 with the tree's units and FAILS with main's units (139 samples with the target active during auto-restart, none down);
  - (e) one live socket after the restart; stop: compositor inactive/success, no socket;
  - (f) first start failing before ready: rouge-session start exit 1, compositor inactive/dead with 0 restarts 5 s later, leader exit 1, no display session, tty1.
  - Found and fixed on the way: the wrapper's 'a socket name not there before' missed anvil reusing a dead socket's name (the counter-check hung in activating);
  - it now takes the socket made after anvil started (newer than a marker).
- 2026-12-19T07:28Z Pushed 132c3b3f to base/session-contract (merged with origin/main; branch added to base.yml's push branches, to be removed at the merge).
  - Base run 50459902919 started; waiting on it with an end (ci-wait, 60 min, then a status read).
- 2026-12-19T08:11Z Base run 50459902919 on 132c3b3f (base/session-contract): success, 42.5 min; x86_64 image 18.4 min, aarch64 14.4 min; every group green.
  - Graphics group: G3 PASS (incl. software chosen by the tool with no option: 'card0 driven by virtio_gpu-virgl'; stop leaves the compositor inactive/success and no socket), G4 recorded,
  - G5 PASS 7/7 ((d) 337 samples across the kill, target never active while the compositor was not ready; (e) one live socket after the restart; (c) start limit leaves no socket; (f) first start failing before ready: rouge-session start rc 1, no restart, leader exit non-zero).
  - Not verified: the lab desktop (Nvidia: should print hardware), a real non-virgl framebuffer card. Spec 34 edited on the branch.
  - Ready for the coordinator's reading; the branch's name in base.yml's push branches is to be removed at the merge.
- 2026-12-19T08:12Z Coordinator: read the branch (units, scripts, leader, tool, tests, spec) and run 50459902919 (42.5 min, every group green; G5's seven checks, 337 samples).
  - Merged into main. Not seen yet: the lab desktop's choice of hardware rendering, which I check at the next lab update
- 2026-12-19T08:12Z checked: After the compositor dies, graphical-session.target is not active until a compositor is ready again (seen: reached again 2 ms after the stop, 1.4 s before a compositor ran), and what was stopped with it is said plainly
- 2026-12-19T08:12Z checked: A normal stop leaves the compositor unit inactive, not failed, and the contract says which exit a compositor must give on SIGTERM;
  - the dead socket and its lock are removed by a named party after a stop and after a kill
- 2026-12-19T08:12Z checked: The session tool chooses software rendering itself where the device has no usable GL, so no option is needed in a VM
- 2026-12-19T08:12Z checked: Spec 34 says what clients get across a compositor restart (nothing: they exit, restarting them is the desktop's), and that the unprivileged-mode message under logind is expected
- 2026-12-19T08:12Z checked: Proven in the Mac VM loop and by the session tests in one base run; read by the coordinator, merged, the desktop's coordinator told
- 2026-12-19T08:12Z done
- 2026-12-19T09:14Z Coordinator, on the lab desktop (Nvidia RTX 5080) after its update to main's image (lab/update.sh, restart 16 s, 0 failed units):
  - 'rouge-session start dev' chose hardware rendering by itself ('the screen's card (card1) is driven by nvidia'), 60 fps from the EGL client. kill -9 of the compositor:
  - the session target inactive and the dead socket removed within about 100 ms, the unit restarted after its one second, ready and the target active again at 1.33 s, the session unit active throughout;
  - a client then draws at 61 fps. Stop: unit inactive with result success, no socket left, the text console back.
  - The same with the desktop's own compositor in the unit (a drop-in under /run, removed after): ready in 243 ms, killed with a client connected: target inactive at 87 ms, back at 1.41 s;
  - the connected client ended with an EGL error (expected: its compositor died), new clients 61 fps on EGL and Vulkan
