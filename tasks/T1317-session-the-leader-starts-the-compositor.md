---
id: T1317
title: Session: the leader starts the compositor itself, in the session's own scope
status: in-progress
owner: t1317-leader
area: os
created: 2026-12-24
updated: 2026-12-24T07:48Z
parent: T1306
---

## Goal

The session's leader starts the compositor itself, as its child in the logind session's own scope, and starts it again after a crash.

Today the leader is a test script, and the compositor is a unit of the person's service manager. The lock screen (T1276) needs two things handed to the compositor and to nothing else: a connection to the account service, and the permission to open at a sign-in. They can only be handed safely from parent to child.

What the desktop sees stays the same: READY=1, exit 0 at SIGTERM, WAYLAND_DISPLAY set by the compositor, graphical-session.target active only while it is ready, the third death in a minute ends the session. The sign-in screen uses the same leader later.

## Done when

- [ ] A page of its design: what systemd does for the compositor's unit today, line by line, and who does it afterwards; agreed by the coordinator before code
- [ ] The leader is a small Rust program with tests; the script and the compositor's unit in the person's manager are gone
- [ ] An open descriptor given at every start and one given only at the first start are shown to arrive in the compositor and nowhere else
- [ ] G3 to G6 and the limits for sign-in and sign-out pass on it, and sign-in is no slower
- [ ] Spec 34 sections 1 to 3 and 5 say how it is now; the desktop's coordinator has agreed what the compositor may rely on

## Log

- 2026-12-24T07:38Z assigned: t1317-leader
- 2026-12-24T07:46Z started
- 2026-12-24T07:46Z Design page: sources read (spec 34, the session's files, the branches of T1223 and T878, T1305 and T1306). Small trials in a build machine (systemd 259, not the image's 261): a marker unit keeps graphical-session.target's rule, and a system unit can run a program in the session's scope with readiness, restarts and a start limit. Writing the page; it weighs a way with no new program beside the decided one.
- 2026-12-24T07:47Z The design page is written and waits for the coordinator's reading; nothing built. It puts first a way with no new program (the session's own system unit runs the compositor), which needs a short trial on the image before it can be chosen, and then the decided Rust leader in full.
- 2026-12-24T07:48Z the coordinator chose the simpler form: the session's own unit runs the compositor; a trial on the test PC decides
