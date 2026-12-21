---
id: T351
title: Session start: the first windows are placed before the strip has its zone, and sit behind it
status: in-progress
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T16:49Z
---

## Goal

Seen by the coordinator on the first play image, started in a VM (1280 by 800) the way the owner will start it: the two windows the session opens at its start (Tasks and Demo) are placed against the whole screen, not the area above the strip, so their bottoms sit behind the strip (Demo by 26 points, Tasks by 24).

The cause, read from the window list: Demo is centered in 1280 by 800 exactly, and Tasks is one cascade step from there. The session's unit is reported ready as soon as the compositor listens, the play set's unit starts at once, and the windows' first frames came before the strip had given its zone. A window opened later (Files, from the strip) is placed above the strip, as designed.

The coordinator's design: the compositor reports the session ready only when every shell process it was given has committed its first surface (so their zones count), or after a short bound, whichever comes first; a shell process that fails does not hold the session past the bound.

## Done when

- [x] A check, written first and seen to fail: with a shell process that gives its zone late, the session is reported ready only after it; with one that never comes, at the bound
- [ ] On the image: at session start the play set's windows lie wholly above the strip (a line in the image's graphics check)
- [x] The compositor's README says when the session is ready; nothing else changes for a window opened later

## Log

- 2026-12-21T14:04Z started
- 2026-12-21T14:06Z Image agent, on the first image of base/kit-play (run 50795208818, compositor at f2016807), in the Mac VM: the placement at start is the same on every start, 3 of 3 session starts.
  - Starts 1 and 2: Demo frame at (140, 6) 1000x788, Tasks at (122, 72) 1100x720; both bottoms at 794 and 792, behind the strip, whose top is near 767.
  - Start 3 (the other order: Tasks mapped first): Tasks at (90, 40), bottom 760 above the strip, because centred on the whole screen it fits; Demo frame at (172, 12) 1000x788, bottom 800, behind the strip.
  - So the windows of the session's start are always placed against the whole screen there; only which one is first varies.
- 2026-12-21T14:06Z Started on kit/t351-session-ready from origin/main (3611e546, with T292).
  - One refinement to the design, sent to the coordinator: on the image the strip is a piece from the shell's folder (dev-strip.shell), not a --shell command, and the painter is a piece with no surface of its own. So every shell process is waited for (pieces and --shell), and a process is in when it commits its first layer surface's first state or binds the painter's global; one left stopped is not waited for. Without the painter rule every session would wait the full bound.
- 2026-12-21T14:06Z Refined by the compositor agent before building, agreed by the coordinator: on the image the strip and the painter are pieces from the shell's folder, not shell commands, and the painter makes no surface. So every shell process is waited for, pieces included; one is counted when it commits its first surface or, for the painter, when it binds the painter's interface; one left stopped is no longer waited for; the wait exists only when the session asks to be told (a notify socket).
- 2026-12-21T14:06Z The coordinator agreed the refinement (14:06): pieces and --shell alike; in at the first layer surface's first commit or at binding the painter's global; one left stopped is no longer waited for; the wait only under NOTIFY_SOCKET.
  - Two additions from the coordinator: the bound's log line is a warning naming each process still waited for, and the README says a piece that makes neither would need a key in its file (none now); the check has a case for the painter's rule.
- 2026-12-21T14:08Z Checks written first (step session_ready in desktop/compositor/test/headless-check.py): (a) a shell process whose zone comes at 0.4 s, (b) one that never makes a surface, (c) no shell, (d) a painter only, (e) one left stopped.
  - On main, pixman: 6 failed, as expected. READY came at 0.014 s; a window opened at READY had its bottom at 580 in an 800x600 output with the zone from 568 (the image's fault, reproduced); no READY at the bound, no warning. (c), (d), (e) pass on main, since READY is at once there.
- 2026-12-21T14:17Z The fix, uncommitted until the full suites pass: READY=1 moves from main.rs into shell.rs (wait_ready, ready_in, the bound READY_BOUND = 2 s from the compositor's start, a warning naming each process not waited for); in at a layer surface's first commit (state.rs, ensure_initial_configure) or at binding the painter's global (painter.rs); a process left stopped is let go (shell.rs, died). A failure to send READY=1 still ends the compositor, now from inside the loop.
  - The new step passes on pixman and GLES: READY at 0.46 s for a zone given at 0.40 s, the tall window's bottom at 564 with the zone from 568; READY at 2.016 s with the warning naming sleep 30; at once with no shell, with a painter only, and with a process that exits 69.
  - Clippy clean, 22 unit tests pass. Full suites running on both renderers.
  - The G7 line for the image is written as a patch against base/kit-play's os/tests/integrity.py (it applies there); it goes to the image agent after the suites.
- 2026-12-21T14:37Z Committed c2217e27 (the checks first, 0c061b2d) and pushed kit/t351-session-ready; desktop run 50823478012 started.
  - Full suites before the push: pixman 1 failed, GLES 1 failed, both timing checks in the stuck step, where this change does nothing (no NOTIFY_SOCKET there), with the Mac's load average at 29 to 40. The stuck step alone, run again: 0 failed on both.
  - The G7 line went to the image agent as a patch against base/kit-play (build/t351/t351-g7.patch in the main checkout), with a copy to the coordinator.
  - The cost on the remote machine with the real strip and painter: measuring now.
- 2026-12-21T14:45Z The cost, measured on the remote machine (headless, pixman, 1280x800, kit's real pieces built from this branch; five runs each, warm). READY=1 is sent this much later than the socket listens, as a median:
  - no shell process: 0 ms (READY at 17 ms from start)
  - the painter only: 37 ms (24 to 51)
  - the strip only: 36 ms (33 to 39)
  - the painter and the strip: 40 ms (35 to 55)
  - The painter was in by binding its global and the strip by its first layer surface, every run; no run reached the bound. On the image in a VM, cold, it will be longer: the strip's first frame there came at 976 ms, and its first commit comes before that frame.
- 2026-12-21T14:56Z Desktop run 50823478012, first attempt: failed on one check outside this change, GLES stage1 'close ID sends the app its close request'.
  - That check reads the probe's close count right after asking for the close, and its own message, read a moment later, shows the close arrived (pings 4 closes 1). It races; this change does nothing there, since that step gives no NOTIFY_SOCKET.
  - All 24 of T351's checks passed in the run, on pixman and GLES. The failed job is being run again.
- 2026-12-21T14:56Z checked: A check, written first and seen to fail: with a shell process that gives its zone late, the session is reported ready only after it; with one that never comes, at the bound
- 2026-12-21T14:56Z checked: The compositor's README says when the session is ready; nothing else changes for a window opened later
- 2026-12-21T15:18Z Desktop run 50823478012 green on its second attempt, head c2217e27. Ready to land; the image's G7 line waits for the landing (the image agent holds it as a local commit on base/kit-play).
- 2026-12-21T15:20Z Landed on main as 16fe7d76 (branch head c2217e27, desktop run 50823478012 green on its second attempt; the first failed one check the change does not reach, a GLES check that reads the close count right after asking for the close).
  - Read by the coordinator: shell.rs's wait, the painter's and the layer surface's hooks, main.rs's end of run. Measured by the agent: READY=1 is 36 to 40 ms later with the strip and the painter, 0 ms with no shell process; no run reached the 2 s bound.
  - Still to see: the image's third push with its pins here, and its G7 line.
- 2026-12-21T15:39Z Main's desktop run on 16fe7d76 is green (50832497587). The image agent has the word for the third push with its pins there.
- 2026-12-21T16:47Z Image agent: on the image with the compositor at 16fe7d76 (run 50836546803, G7), the first windows are still placed against the whole screen (Demo's frame bottom 794, Tasks 792, strip top 767), while READY=1 is sent once every shell process is in (697 ms in G3's session on the same runner). Looking at the order of events in the Mac VM next.
- 2026-12-21T16:48Z Not fixed on the image. The third push's run (50836546803, pins at 16fe7d76) is red on one line: the session's first windows still open behind the strip (Demo's bottom at 794 and Tasks' at 792, the strip's top at 767), at the same places as before the fix. The compositor's log on the same runner shows the wait working as designed (painter, background and strip each in, READY=1 at 697 ms), so the fault is in what counts as in, or in the placement, not in the wait.
  - Read by the coordinator in the code: a strip counts as in at the first commit that puts its layer surface in the layout (state.rs, ensure_initial_configure), on the claim that its exclusive zone is in the layout with or without a buffer. The image says that claim does not hold for our strip there.
  - The branch's own check (session_ready) passed in the workflow while the image fails, so the check does not reproduce what the image does; that gap is part of the fix.
  - Given to the compositor agent ahead of T357. No merge of the play image on this run.
- 2026-12-21T16:49Z started
