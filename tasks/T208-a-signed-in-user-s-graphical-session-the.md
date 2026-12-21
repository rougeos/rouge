---
id: T208
title: A signed-in user's graphical session: the place where the desktop runs
status: done
owner: session agent
area: os
created: 2026-12-18
updated: 2026-12-19T02:34Z
---

## Goal

Brick 1 of the plan (specs/os-plan.md): the desktop needs a place to run.

Today nothing on the image starts a graphical session for a signed-in user: the test tool runs the test compositor as root, and on 2026-12-18 a user's app could reach it only after its socket was opened by hand.

Wanted:
- after a user signs in,
- that user's own session exists the way a desktop expects it: a logind session on the seat,
- the user's service manager,
- the runtime folder,
- the session bus,
- PipeWire and the portals,
- and one named unit that is the compositor,
- running as the user,
- which logind hands the screen and the input devices.

The TEST image puts the test compositor (anvil) behind that name; the desktop's own compositor takes its place when the desktop is an element (kit's T074).

Also written down: how the sign-in screen, which the desktop draws, starts before anyone is signed in and hands over to the user's session. Not in scope: drawing a sign-in screen.

## Done when

- [x] Spec: the session contract the desktop builds on (what runs, as whom, under which names, what the compositor is given, the sign-in screen's place), in specs/ and agreed with the desktop coordinator
- [x] In the TEST image, one command after sign-in starts the user's graphical session with the test compositor running as the user; a second one ends it; sign-out ends it
- [x] A VM test in every build: a user signs in, the session starts, a client and a Flatpak app draw in it as that user with nothing opened by hand
- [x] Checked by the coordinator on the lab desktop (Nvidia) and merged

## Log

- 2026-12-18T22:42Z started
- 2026-12-18T22:43Z started
- 2026-12-18T22:46Z Worktree build/worktrees/session on base/session from origin/main.
  - Design: system template rouge-session@USER.service (User=, PAMName=rouge-signin, TTYPath=/dev/tty8, type wayland) whose leader imports the logind session's variables into the user manager and starts the user unit rouge-compositor.service (session.slice, BindsTo graphical-session.target);
  - TEST image fills it with anvil. VM test goes into the integrity graphics group (its job is 8 min, the shortest).
- 2026-12-18T22:52Z Pushed 5a196887 to base/session (TEST element test/session.bst: rouge-session@.service, leader, user unit rouge-compositor.service with anvil, rouge-session command; integrity G3/G4 in the graphics group).
  - Base run 50405309648 started.
- 2026-12-18T22:53Z Spec draft specs/34-session.md written (not pushed yet: waiting for run 50405309648 to end before the next push).
- 2026-12-18T22:57Z Coordinator: read the draft of spec 34 and the units on the branch (5a196887 and the working tree). The shape is right: no new privileged program, one user unit as the contract.
  - Sent to the desktop coordinator for agreement on four points (the unit's name and skeleton, the readiness rule, the seat by XDG_SESSION_ID, the shell's units under graphical-session.target) and two questions of its own (restart on a crash, unit names).
  - To check at review: what the leader's 'start --wait' does when the compositor's unit restarts; a lab check on the desktop with Nvidia, no --software
- 2026-12-18T22:58Z The desktop coordinator agrees to the contract's four points (2026-12-18), with additions sent to the agent for its next push: the unit takes WAYLAND_DISPLAY out of the manager's environment when it stops;
  - 'session up' means the compositor is ready and no more (no shell unit required; rouge-shell.service reserved);
  - Restart=on-failure with a start limit of three in a minute, the session surviving a restart, to be proven by killing the compositor in the VM test (same logind session, seat taken again, the target and a unit hanging off it restarted, three kills end the session cleanly)
- 2026-12-18T23:00Z Coordinator's changes (restart with a start limit, contract wording).
  - Checked in an OrbStack user manager (systemd 259): 'systemctl --user start --wait' returns at the first death of a unit with Restart=on-failure (it would end the session), so the leader must watch the unit's final state;
  - with BindsTo=graphical-session.target the target stays active through an auto-restart and a PartOf helper is NOT restarted;
  - with Wants= plus an ExecStopPost that stops the target (--no-block), the target goes down and up and the helper is restarted;
  - StartLimitBurst=3 counts starts, so in the session's first minute the third death ends it.
- 2026-12-18T23:02Z Changes for the next push ready (not pushed: run 50405309648 in progress): leader watches the compositor unit's final state instead of start --wait (checked against a fake compositor in an OrbStack user manager: survives a death, exits 1 past the limit, TERM stops it and clears the variables);
  - TEST unit Restart=on-failure, StartLimitBurst=3/60 s, Wants= + ExecStopPost stop of graphical-session.target instead of BindsTo;
  - new G5 (restart in the same session, target and PartOf helper restarted, client draws again; three deaths end the session, sign-out works);
  - spec 34 sections 1, 3, 5, 7 (questions 5 to 8 agreed with the desktop coordinator), 8.
- 2026-12-18T23:35Z Run 50405309648 (5a196887): all green but integrity graphics: G3 failed only on the Flatpak draw (the client dlopens libwayland-client, so the test runtime lacked it);
  - everything else passed: logind session c3 on seat0/tty8 type wayland, Service=rouge-signin, leader in session-c3.scope;
  - anvil uid 1000 in user@1000.service/session.slice/rouge-compositor.service with XDG_SESSION_ID=c3, 3 DRM and 4 input fds, no root anvil, seatd inactive; client drew 49280/49280 px, 599 frames;
  - inside the sandbox WAYLAND_DISPLAY set; stop, sign-out after stop, sign-out with the session running all clean.
  - G1/G2 pass. G4 recorded (dbus-daemon, PipeWire, WirePlumber running; portal frontend without any backend). Pushed 8a045726 (fix plus the coordinator's restart changes and G5); run 50411427336.
- 2026-12-19T00:27Z Run 50411427336 (8a045726): only integrity graphics red.
  - G5 (a) and (b) pass: anvil killed came back in the same session c3 (same leader, 3 DRM and 4 input fds, NRestarts 1), graphical-session.target stopped and reached again, the PartOf helper restarted (new pid), client drew 49280/49280 px after the restart. (c):
  - 3 deaths in 8 s ended the session (no display session, tty1, sign-out rc 0) but the failed compositor unit was garbage-collected (CollectMode), read as 'inactive dead', and the leader exited 0:
  - CollectMode removed, check now wants failed/failed;
  - leader resets the unit before a new session. G3's Flatpak install broke on my repo-script change (ls under pipefail): fixed.
  - Pushed bc6e51b0, run 50418041313.
- 2026-12-19T01:05Z Base run 50418041313 on head bc6e51b0: green.
  - G3 pass (Flatpak app with only sockets=wayland drew 49280/49280 px, 601 frames; WAYLAND_DISPLAY=wayland-1 inside the sandbox), G4 recorded, G5 pass (restart in the same session; 3 deaths in 8 s: compositor failed/failed, session unit failed, no display session, tty1, sign-out rc 0).
  - G1/G2 unchanged and pass. Done-when items 1 to 3 are ready for the coordinator's check; the lab check and merge are the coordinator's.
- 2026-12-19T01:05Z checked: A VM test in every build: a user signs in, the session starts, a client and a Flatpak app draw in it as that user with nothing opened by hand
- 2026-12-19T01:05Z checked: In the TEST image, one command after sign-in starts the user's graphical session with the test compositor running as the user; a second one ends it; sign-out ends it
- 2026-12-19T01:28Z Merged origin/main (dev image, T216) into base/session: 11bc515e [skip ci], both sides' tests and groups kept.
  - Tried the dev account in a Mac VM (run 50414087971's image, session files under /run): rouge-session start dev works as for any user (session c8 on seat0/tty8, rouge-signin, anvil as dev in session.slice), a client draws, anvil killed comes back in the same session (NRestarts 1);
  - after stop dev's lingering manager stays with no session variable left; a second start works;
  - sign-out exits 0, leaves no process, the manager inactive and not restarted 10 s later (logind state closing), folder unmounted.
- 2026-12-19T01:28Z Coordinator: read the units and the two scripts again on the merged tree, and the agent's trial with the dev image's account (lingering on): start, draw, a killed compositor back in the same session, stop leaving nothing stale in the manager, sign-out ending everything.
  - Run 50418041313 on bc6e51b0 was green in every job. Merged to main with spec 34 (after the agent merged main in and kept both sides' tests).
  - No outside review for this piece, by the coordinator's judgment: it is in the TEST image only, nothing new runs as root or listens, and only root can start a session;
  - the move into the product with a sign-in screen (spec 34 section 6) is where both harnesses read it. Next: main's run on the combined tree, then the lab desktop without --software
- 2026-12-19T01:28Z checked: Spec: the session contract the desktop builds on (what runs, as whom, under which names, what the compositor is given, the sign-in screen's place), in specs/ and agreed with the desktop coordinator
- 2026-12-19T02:24Z Coordinator's check on the lab desktop (RTX 5080, Nvidia's driver 620.85.02), from main's run 50425448809: rouge-session start dev, with no --software.
  - First result: the compositor failed three times and the session ended cleanly, as the contract says (start limit, leader exits non-zero):
  - Nvidia's device nodes (/dev/nvidiactl, /dev/nvidia0) did not exist, a user cannot create them (root's test tool always could, which is why nobody saw it), so Nvidia's EGL found no device and Mesa was tried on Nvidia's GBM device.
  - With the nodes made by hand (nvidia-modprobe as root), the same command brought anvil up as the user in session.slice on the card (OpenGL ES 3.2 NVIDIA, hardware acceleration enabled),
  - a client drew (picture read: one window on the 2560x1440 screen; two clients were started, egl and vulkan, and I cannot say which one the picture shows), a killed compositor came back in the same session, stop and sign-out left no process of the user and the system running.
  - So the session brick holds on Nvidia; the missing nodes are a fault of the Nvidia image, T234. After a fresh start the nodes are absent again (checked)
- 2026-12-19T02:24Z checked: Checked by the coordinator on the lab desktop (Nvidia) and merged
- 2026-12-19T02:24Z done
- 2026-12-19T02:34Z Correction to the lab entry above:
  - the nodes were made by nvidia-smi -L as root (Nvidia's library makes them when root uses it),
  - not by nvidia-modprobe,
  - which the image does not have: the command given fell through to its second half. /dev/nvidia-modeset was not among the nodes present when the session worked
