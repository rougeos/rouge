---
id: T241
title: Compositor: the shell's processes get their own connections, and layer-shell only there
status: done
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-19T09:13Z
---

## Goal

Brick 3, next stage.

The desktop's own pieces (background, menu bar, dock, overlays, notifications, the launcher) are kit apps drawing layer-shell surfaces, in processes separate from the compositor, so that none of them can take the compositor down.

An ordinary app must never be able to do the same (the outside review, T239: layer-shell open to every client lets any app cover the screen).

The coordinator's design, 2026-12-19:
- the shell's processes are those the compositor starts itself, each on a connection the compositor creates and hands over as a descriptor (never a path another process could open);
- layer-shell and any later privileged protocol are offered on those connections only.

The compositor restarts a shell process that dies, with a limit, and the desktop stays usable without it.

## Done when

- [x] The compositor starts the commands it is given as shell processes, each on its own handed-over connection;
  - layer-shell is offered there and nowhere else (the development flag that opened it to all is removed); a headless check shows an ordinary client cannot bind it and a shell process can.
- [x] A shell process that exits or is killed is started again, at most a few times a minute; the compositor and the other clients are unaffected; a check holds it.
- [x] A layer surface is laid out as the protocol asks (anchors, exclusive zone, layers under and over windows, keyboard interactivity), windows avoid exclusive zones, checked headless with a test client.
- [x] On the dev image in a VM: a kit app as the background surface under the canvas's window (with T242), pictures read by the coordinator.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-19T04:45Z started
- 2026-12-19T04:45Z Started by the compositor's agent on kit/t241 with the coordinator's design (in spec 02): shell processes are started by the compositor on connections it hands over; layer-shell only there;
  - restart with a limit.
- 2026-12-19T04:52Z Branch kit/t241 from main (d29227e7 line).
  - Committed and pushed 074e7fe4 (shell processes on handed-over socket pairs, layer-shell filtered to them, --layer-shell removed; layer layout: exclusive zones, keyboard interactivity), 33402966 (probe as a shell process, headless checks), 0d5ed50b (README).
  - Headless check, both renderers, checked build: 167 steps pass, 0 fail; clippy -D warnings clean.
- 2026-12-19T04:57Z Coordinator's additions: exit 69 leaves a shell process stopped with its last stderr line logged; a dead bar's exclusive zone is held through restarts and released at the restart limit.
  - Checks added; 183 steps pass on both renderers, clippy clean. First run 50445624144 (0d5ed50b) was green; pushed again.
- 2026-12-19T05:02Z desktop run 50446122360 on kit/t241 head cbbd0526: green. First three Done-when items stand on the branch (headless); the VM item waits for T242.
- 2026-12-19T05:02Z checked: The compositor starts the commands it is given as shell processes, each on its own handed-over connection;
  - layer-shell is offered there and nowhere else (the development flag that opened it to all is removed); a headless check shows an ordinary client cannot bind it and a shell process can.
- 2026-12-19T05:02Z checked: A shell process that exits or is killed is started again, at most a few times a minute; the compositor and the other clients are unaffected; a check holds it.
- 2026-12-19T05:02Z checked: A layer surface is laid out as the protocol asks (anchors, exclusive zone, layers under and over windows, keyboard interactivity), windows avoid exclusive zones, checked headless with a test client.
- 2026-12-19T05:02Z The first three items landed on main as 9772de71 (the coordinator read the code that starts shell processes and marks their connections, the branch's run 50446122360 and the check's log: 183 steps on both renderers).
  - Not proven and written in the README: a shell process that passes its descriptor on to a child of its own gives that child the shell's connection; nothing has run on the screen backend yet;
  - the configure on a change of the output's size; the two middle layers' ordering.
  - The VM item waits for the framework's side (T242).
- 2026-12-19T07:54Z Found on the lab run of the landed compositor (the base system's coordinator's observation):
  - the cascade for new windows counts every window since the compositor started and never comes back when windows close (the fourth window of a session opened 96 px from the centre with no other window on screen).
  - To fix with the next change to the compositor: the offset follows the windows that are open (first free step), and a headless check holds it.
- 2026-12-19T08:45Z Merged origin/main. Cascade: check written first and seen to fail (a window opened after three closed ones at 96 px from the centre), then fixed (first free step among shown windows);
  - middle-layer ordering and on-demand keyboard checks added, both passed on their first run (the compositor already did it; one sample point in the top-layer check was mine and wrong, moved).
  - 203 steps pass on both renderers, clippy clean. Pushed.
- 2026-12-19T08:49Z desktop run 50466884068 on kit/t241 head 186eb230: green.
- 2026-12-19T08:49Z The cascade fix and the two missing checks landed on main as 4afd210e (the coordinator read the change to the placement and the branch's run 50466884068; the cascade's check was seen to fail first, the two others passed as written; 203 steps on both renderers).
  - The element's pin in the image moves with stage two of T240 or after it.
- 2026-12-19T09:13Z The desktop workflow's run on main for the cascade landing (50467306142, 4afd210e) is green.
- 2026-12-19T09:13Z checked: On the dev image in a VM: a kit app as the background surface under the canvas's window (with T242), pictures read by the coordinator.
- 2026-12-19T09:13Z checked: Checked by the coordinator and on main.
- 2026-12-19T09:13Z done

## Result

The compositor starts the desktop's pieces itself, each on a connection it hands over, and only those may draw shell surfaces: on main as 9772de71 (the stage) and 4afd210e (the cascade found on the lab's card, and two checks).

Proven by the headless check (203 steps on both renderers, in the desktop workflow, green on main), and on the dev image in a VM with the framework's background as the shell process

and the canvas's window over it (T242's run, picture read by the coordinator: shown 829 ms after ready, started again 100 ms after a kill with the window keeping its place, a clean stop).

Not proven: a second screen, the configure on a change of the output's size; a shell process that hands its connection to a child of its own gives it shell rights, which is written in the README.
