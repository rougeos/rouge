---
id: T208
title: A signed-in user's graphical session: the place where the desktop runs
status: in-progress
owner: session agent
area: os
created: 2026-12-18
updated: 2026-12-19T00:27Z
---

## Goal

Brick 1 of the plan (specs/os-plan.md): the desktop needs a place to run. Today nothing on the image starts a graphical session for a signed-in user: the test tool runs the test compositor as root, and on 2026-12-18 a user's app could reach it only after its socket was opened by hand. Wanted: after a user signs in, that user's own session exists the way a desktop expects it: a logind session on the seat, the user's service manager, the runtime folder, the session bus, PipeWire and the portals, and one named unit that is the compositor, running as the user, which logind hands the screen and the input devices. The TEST image puts the test compositor (anvil) behind that name; the desktop's own compositor takes its place when the desktop is an element (kit's T074). Also written down: how the sign-in screen, which the desktop draws, starts before anyone is signed in and hands over to the user's session. Not in scope: drawing a sign-in screen.

## Done when

- [ ] Spec: the session contract the desktop builds on (what runs, as whom, under which names, what the compositor is given, the sign-in screen's place), in specs/ and agreed with the desktop coordinator
- [ ] In the TEST image, one command after sign-in starts the user's graphical session with the test compositor running as the user; a second one ends it; sign-out ends it
- [ ] A VM test in every build: a user signs in, the session starts, a client and a Flatpak app draw in it as that user with nothing opened by hand
- [ ] Checked by the coordinator on the lab desktop (Nvidia) and merged

## Log

- 2026-12-18T22:42Z started
- 2026-12-18T22:43Z started
- 2026-12-18T22:46Z Worktree build/worktrees/session on base/session from origin/main. Design: system template rouge-session@USER.service (User=, PAMName=rouge-signin, TTYPath=/dev/tty8, type wayland) whose leader imports the logind session's variables into the user manager and starts the user unit rouge-compositor.service (session.slice, BindsTo graphical-session.target); TEST image fills it with anvil. VM test goes into the integrity graphics group (its job is 8 min, the shortest).
- 2026-12-18T22:52Z Pushed 5a196887 to base/session (TEST element test/session.bst: rouge-session@.service, leader, user unit rouge-compositor.service with anvil, rouge-session command; integrity G3/G4 in the graphics group). Base run 50405309648 started.
- 2026-12-18T22:53Z Spec draft specs/34-session.md written (not pushed yet: waiting for run 50405309648 to end before the next push).
- 2026-12-18T22:57Z Coordinator: read the draft of spec 34 and the units on the branch (5a196887 and the working tree). The shape is right: no new privileged program, one user unit as the contract. Sent to the desktop coordinator for agreement on four points (the unit's name and skeleton, the readiness rule, the seat by XDG_SESSION_ID, the shell's units under graphical-session.target) and two questions of its own (restart on a crash, unit names). To check at review: what the leader's 'start --wait' does when the compositor's unit restarts; a lab check on the desktop with Nvidia, no --software
- 2026-12-18T22:58Z The desktop coordinator agrees to the contract's four points (2026-12-18), with additions sent to the agent for its next push: the unit takes WAYLAND_DISPLAY out of the manager's environment when it stops; 'session up' means the compositor is ready and no more (no shell unit required; rouge-shell.service reserved); Restart=on-failure with a start limit of three in a minute, the session surviving a restart, to be proven by killing the compositor in the VM test (same logind session, seat taken again, the target and a unit hanging off it restarted, three kills end the session cleanly)
- 2026-12-18T23:00Z Coordinator's changes (restart with a start limit, contract wording). Checked in an OrbStack user manager (systemd 259): 'systemctl --user start --wait' returns at the first death of a unit with Restart=on-failure (it would end the session), so the leader must watch the unit's final state; with BindsTo=graphical-session.target the target stays active through an auto-restart and a PartOf helper is NOT restarted; with Wants= plus an ExecStopPost that stops the target (--no-block), the target goes down and up and the helper is restarted; StartLimitBurst=3 counts starts, so in the session's first minute the third death ends it.
- 2026-12-18T23:02Z Changes for the next push ready (not pushed: run 50405309648 in progress): leader watches the compositor unit's final state instead of start --wait (checked against a fake compositor in an OrbStack user manager: survives a death, exits 1 past the limit, TERM stops it and clears the variables); TEST unit Restart=on-failure, StartLimitBurst=3/60 s, Wants= + ExecStopPost stop of graphical-session.target instead of BindsTo; new G5 (restart in the same session, target and PartOf helper restarted, client draws again; three deaths end the session, sign-out works); spec 34 sections 1, 3, 5, 7 (questions 5 to 8 agreed with the desktop coordinator), 8.
- 2026-12-18T23:35Z Run 50405309648 (5a196887): all green but integrity graphics: G3 failed only on the Flatpak draw (the client dlopens libwayland-client, so the test runtime lacked it); everything else passed: logind session c3 on seat0/tty8 type wayland, Service=rouge-signin, leader in session-c3.scope; anvil uid 1000 in user@1000.service/session.slice/rouge-compositor.service with XDG_SESSION_ID=c3, 3 DRM and 4 input fds, no root anvil, seatd inactive; client drew 49280/49280 px, 599 frames; inside the sandbox WAYLAND_DISPLAY set; stop, sign-out after stop, sign-out with the session running all clean. G1/G2 pass. G4 recorded (dbus-daemon, PipeWire, WirePlumber running; portal frontend without any backend). Pushed 8a045726 (fix plus the coordinator's restart changes and G5); run 50411427336.
- 2026-12-19T00:27Z Run 50411427336 (8a045726): only integrity graphics red. G5 (a) and (b) pass: anvil killed came back in the same session c3 (same leader, 3 DRM and 4 input fds, NRestarts 1), graphical-session.target stopped and reached again, the PartOf helper restarted (new pid), client drew 49280/49280 px after the restart. (c): 3 deaths in 8 s ended the session (no display session, tty1, sign-out rc 0) but the failed compositor unit was garbage-collected (CollectMode), read as 'inactive dead', and the leader exited 0: CollectMode removed, check now wants failed/failed; leader resets the unit before a new session. G3's Flatpak install broke on my repo-script change (ls under pipefail): fixed. Pushed bc6e51b0, run 50418041313.
