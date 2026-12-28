---
id: T351
title: Session start: the first windows are placed before the strip has its zone, and sit behind it
status: done
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-27T21:33Z
---

## Goal

Seen by the coordinator on the first play image, started in a VM (1280 by 800) the way the owner will start it: the two windows the session opens at its start (Tasks and Demo) are placed against the whole screen, not the area above the strip, so their bottoms sit behind the strip (Demo by 26 points, Tasks by 24).

The cause, read from the window list: Demo is centered in 1280 by 800 exactly, and Tasks is one cascade step from there. The session's unit is reported ready as soon as the compositor listens, the play set's unit starts at once, and the windows' first frames came before the strip had given its zone. A window opened later (Files, from the strip) is placed above the strip, as designed.

The coordinator's design: the compositor reports the session ready only when every shell process it was given has committed its first surface (so their zones count), or after a short bound, whichever comes first; a shell process that fails does not hold the session past the bound.

## Done when

- [x] A check, written first and seen to fail: with a shell process that gives its zone late, the session is reported ready only after it; with one that never comes, at the bound
- [x] On the image: at session start the play set's windows lie wholly above the strip (a line in the image's graphics check)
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
- 2026-12-21T16:55Z Reopened for the image's failure (run 50836546803: the first two windows still below the strip's top). Cause (a), with evidence:
  - kit/t351-zone-ready e3f63850 logs each shell layer commit while READY=1 waits (its buffer, its exclusive zone, the usable area after it), and the READY line names the usable area.
  - On the remote machine, kit's real painter and dev strip started as the session starts them, under NOTIFY_SOCKET, and a window opened at READY=1, three starts on each renderer: every time, the strip's first commit has no buffer and exclusive zone Neutral (0); the strip is let in on it, READY=1 goes 53 to 100 ms after start with the usable area 0,0 1280x800, and the window is placed to 790 against a strip from 768. It stays there.
  - So the strip gives its zone on a later commit, after its first layout (kit, backend-rune shell.rs laid_out). Its order of events (configure, first buffer, zone) is being read next, with READY held to the bound so every commit is logged.
- 2026-12-21T16:59Z Image agent, order of events on the image (compositor at 16fe7d76, Mac VM): READY=1 at 479 ms right after dev-strip counted in at its first layer surface; Demo mapped 160 ms later and Tasks 710 ms later, both against the whole screen; the strip's first frame 920 ms after it counted in.
  - Same image, strip long in, the play set reopened: Tasks centred above the strip (bottom 743), Demo fitted (frame 0 to 767). So placement uses the usable area; the strip's zone does not count yet when the first windows are placed.
  - Whether its first commit lacks the zone or the zone counts only once mapped could not be told from outside (no protocol log reachable); sent to the compositor agent.
- 2026-12-21T17:08Z Cause found by the compositor agent, with each layer commit logged (remote machine, both renderers, the real painter and strip): the strip's first commit carries no reserved zone, nor does its first buffer; the zone (29 points) comes on a later commit, because the framework sets it from its first layout, which follows its first frame. So counting the strip in at its first commit sends READY=1 with the whole screen still usable.
  - Ruled by the coordinator, of the agent's three ways: the piece says it. A shell piece's file declares that it reserves space, and such a process is in when one of its layer surfaces holds a zone in the layout (to the 2 s bound, as before); the others as now. No guess from timing or from anchors. Not chosen: making every shell process wait for its first buffer (it needs the framework to lay out before its first frame, deeper, and the background's first frame would hold every start), and guessing from a surface anchored across an edge (a bar that reserves nothing would hold every start to the bound).
  - Follow-up noted, not in this fix: the framework could send a zone the app gives as a fixed size with its first commit, so the wait is shorter.
- 2026-12-21T17:14Z The order of the strip's commits, with READY held to the bound so each is logged (remote machine, kit's real strip, pixman and gles, 2 starts each, the same every time):
  - first commit: no buffer, zone Neutral (counted in here until now);
  - 85 ms later the configure is answered; 9 ms after that the first buffer, zone Neutral, then another buffer, Neutral;
  - the zone, Exclusive(29), on the next commit, within 2 ms (kit's laid_out, after its first layout), usable area 1280x771.
  - The coordinator chose the way: the piece says it reserves space (reserves = yes in its piece file, kit-react shell-piece --reserves, --shell-reserving on the command line), and such a process is in once one of its layer surfaces holds a non-zero zone in the layout.
  - Checks committed first, cffaa421 (failing on main): the probe's zone-later (first commit and first buffer without the zone, as kit's), a window opened at READY above the zone, both renderers, 3 FAIL each; kit's real painter and strip from a pieces folder written by kit-react shell-piece under our compositor (new behaviour part session-start, shard 2), run on the remote machine. The compositor now logs the usable area when it changes.
- 2026-12-21T17:26Z The fix, 5fd6d021 (with d813157f, a check's reading of the new log line):
  - a piece says it reserves space: reserves = yes in its piece file (yes or no, anything else makes the file bad), --shell-reserving CMD on the command line, kit-react shell-piece --reserves; such a process is in once one of its layer surfaces holds a non-zero exclusive zone after arrange (binding the painter's global does not count for it); any other as before;
  - at the bound the warning says why for each (no zone yet, for one that reserves);
  - README (pieces' keys and the session's side) and kit/docs/shell-surfaces.md say it, and what a piece that reserves without saying so gets (windows placed before its zone stay there).
  - Checks after the fix:
  - headless session_ready on pixman and gles: all pass, (f) and the new (g) (a declared piece with no zone holds READY to the bound, the warning names it and why) included; full headless suite pixman 0 failed; unit tests 23 pass (a new one for the key); clippy clean; kit's piece tests 7 pass.
  - kit's session-start on the remote machine (real painter and strip from pieces written by kit-react shell-piece --reserves): READY at 920 ms (pixman) and 185 ms (gles) with usable 1280x771, the window opened at READY fitted to 743 tall, bottom 771, the strip from 771: PASS 4 of 4. The same check with the strip not declared: FAIL 4 of 4 (READY at 48 and 71 ms, usable 1280x800, window bottom 794).
  - Workflows: desktop 50857777317 and kit (with our compositor built) 50857771621 on d813157f.
- 2026-12-21T22:31Z Resumed after a stop by a usage limit (about 17:47 to 22:30 UTC). Runs on d813157f: desktop 50857777317 green; kit 50857771621 green, every job on both architectures, the compositor job included. Reading whether behaviour-2 judged session-start (not UNJUDGED) next.
- 2026-12-21T22:37Z Kit run 50857771621 judged session-start on arm64: PASS 4 of 4 (READY at 298 ms pixman and 375 ms gles, usable 1280x771, the window opened at READY bottom 771, the strip from 771). On x86_64 it is UNJUDGED, as painter.py is: the compositor job is arm64 only. Head d813157f, ready for the coordinator's reading.
- 2026-12-21T22:37Z The fix landed on main as 05105312 (branch d813157f; desktop run 50857777317 and kit run 50857771621 both green, read by the coordinator; the shard table merged by hand, the new part session-start in shard 2, the one job with our compositor; 38 parts in 3 shards).
  - A shell piece that reserves space says so (reserves = yes in its piece file; kit's shell-piece --reserves; --shell-reserving for a command line), and READY waits until a layer surface of it holds a non-zero zone, to the 2 s bound, with a warning naming the piece if it never does.
  - Seen failing first at the commit before the fix: the compositor's own check (READY with the whole screen usable, a window's bottom at 580 against a zone from 568) and the framework's check of the real strip under our compositor (4 of 4 failing); 4 of 4 passing after.
  - To watch: if the strip's first frame ever comes later than 2 s, READY goes at the bound and the first windows are placed against the whole screen again. Not yet seen on an image: the next pin move carries it.
- 2026-12-21T23:56Z Measured on real hardware by the Mac coordinator, 2026-12-21 (an M1 laptop, the play set from the image at c44922df, started cold from a network disk): the strip drew its first frame after 5,499 ms, past the 2,000 ms bound, the compositor logged the WARN naming painter, background and dev-strip, and the Demo window was placed with its bottom edge behind the strip. This is the risk written down when the fix landed. The bound cannot be made long enough for every start; the remedy is to fit again, once, a window that was placed before a reserving piece arrived and that the person has not touched. Given to the scale agent with T361, which builds the same mechanism for a change of scale.
- 2026-12-22T00:00Z base/kit-pins run 50917466374 (pins 05105312): G7's first-windows line failed on the x86_64 CI VM (software rendering).
  - Ours sent READY=1 at the 2000 ms bound, the strip (reserves = yes) having no exclusive zone yet; Demo was placed at frame (140,6) 1000x788, bottom 794, against the strip's top at 767.
  - Everything else in G1 to G7 passed, the T353 typing with no focus included.
  - Sent to the compositor agent and both coordinators; nothing pushed.
- 2026-12-22T00:00Z 2026-12-22: the same case failed the image's check in the workflow (base/kit-pins, run 50917466374, one line of G7: the strip's zone came after the 2,000 ms bound on the x86_64 test machine, which draws in software; everything else in G1 to G7 passed). Ruled by the coordinator, with the OS coordinator's agreement: no longer bound; a window placed before a reserving piece's zone arrived is placed again when it does (built on T361's mechanism, landed with it). The play image's pin move waits on that.
- 2026-12-22T00:01Z G7's first-windows line now waits for ours' 'the usable area is now' line (the strip's zone, bounded 60 s) and for the two windows to stay still 2 s, before reading them (local commit on base/kit-pins, not pushed).
  - It goes out with the pin move to the re-placement fix, pushed with no job named.
- 2026-12-22T00:29Z checked: A check, written first and seen to fail: with a shell process that gives its zone late, the session is reported ready only after it; with one that never comes, at the bound
- 2026-12-22T00:29Z The late panel is handled on main (a56036dd, with T361): the first windows are placed again once when the strip's zone arrives, whatever the delay. The READY rule and its 2 s bound are unchanged. To be seen on the next play image and on the laptop's cold start.
- 2026-12-22T02:09Z blocked: the coordinator: the fix is on main; what is left is the coordinator's look on the booted play image (the first windows placed clear of the strip), which comes with the image whose pins are moving now
- 2026-12-27T21:33Z checked: On the image: at session start the play set's windows lie wholly above the strip (a line in the image's graphics check)
- 2026-12-27T21:33Z done

## Result

The first windows of a session open clear of what reserves space at the screen's edges. On the image: base run 52153791241 on main, read in its log. The windows' bottoms are at 767 and 759, the strip's top line at 767.
