---
id: T208
title: A signed-in user's graphical session: the place where the desktop runs
status: in-progress
owner: session agent
area: os
created: 2026-12-18
updated: 2026-12-18T22:46Z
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
