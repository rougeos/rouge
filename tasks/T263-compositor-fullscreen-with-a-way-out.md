---
id: T263
title: Compositor: fullscreen with a way out that never depends on the app
status: done
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-22T00:15Z
---

## Goal

A window can be fullscreen in our compositor, and a person can always leave it without the app's help (an owner's principle: an app can never trap the user).

A minimal fullscreen was added beside the shape protocol (T120) to test its rules and came back from two outside readings with faults each time:
- decisions read from the state the client asked for and not the one in force,
- a restore rectangle lost between maximize and fullscreen,
- a window dragged out of fullscreen snapping back at the client's next commit,
- a client that never acknowledges staying fullscreen.

The coordinator took it out of that change.

This task builds it on one rule:
- the compositor's own mode for a window (normal, maximized, fullscreen, with one saved place and size) is the truth, for drawing, hit-testing and placement;
- the client's acknowledgement only decides when its buffer's size follows.

A window the compositor has taken out of fullscreen is out, whatever its client does.

## Done when

- [x] A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- [x] Built with checks first: every sequence of maximize, fullscreen and back keeps the saved place and size; a client that never acknowledges;
  - a client that has stopped reading is taken out by the modifier drag and stays out; unmap and map again;
  - client-chosen sizes near the integer limits.
- [ ] Read by both outside reviewers before the image's pin carries it; checked by the coordinator and on main.

## Log

- 2026-12-21T00:42Z started
- 2026-12-21T00:42Z Started: design first (mode, transitions, the guarantee, layers, findings answered), to the coordinator before any code.
- 2026-12-21T00:43Z Design written in desktop/compositor/docs/window-frames.md (section 'Fullscreen and maximize: the window's mode'), kit/t120 at 71b9e1a8 [skip ci], main merged first.
  - Sent to the coordinator; waiting for its answer before any code.
- 2026-12-21T00:43Z checked: A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- 2026-12-21T00:44Z checked: A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- 2026-12-21T00:44Z The design (desktop/compositor/docs/window-frames.md, 'Fullscreen and maximize: the window's mode', kit/t120 at 71b9e1a8) is read and agreed by the coordinator:
  - one mode per window (normal, maximized, fullscreen with where it goes back to) and one saved rectangle, changed only by the compositor and deciding placement, drawing and hits;
  - the client's acknowledgement decides only when its buffer follows; until then a black backdrop (into fullscreen) or a crop (out of it);
  - a window taken out by the person is out at once.
  - Rulings: the taken-out mark is the client's, so that a client cannot answer with a new fullscreen window, and holds until the person next presses or types in one of its windows;
  - popups stay above; no variant for minimize until the owner's answer; all of it in one file for the outside reviews.
- 2026-12-21T00:47Z Design agreed with four rulings (the mark is the client's; popups above a fullscreen window and the overlay keeps the pointer; the backdrop shows the default pointer and the drag works from it; no minimize).
  - Building in src/mode.rs; checks first.
- 2026-12-21T00:52Z Checks first: step 'modes' (rows R1-R14, the orders, the guarantee, layers, popup, backdrop, frame time);
  - on the code before the mode, the first 34 failed (the layers part needed a shell process of the check's own, fixed). src/mode.rs written and wired (requests, zoom, the drag, unmap, map, commit, refit, clip, backdrop, the client's mark, the default pointer over no client's surface).
  - Running.
- 2026-12-21T00:56Z Found and fixed a deadlock the new hit-testing exposed: surface_under held the layer map's lock while hitting windows, and the clip of a maximized window asks for the usable area, which takes that lock (seen with gdb in the build machine, installed there for it).
  - The map is now locked per look.
- 2026-12-21T00:58Z modes step: 39 of 40 pass locally on pixman after the fixes (pixels read away from the pointer; the last was the check counting a click as one button event). Full suites next.
- 2026-12-21T01:38Z Built: src/mode.rs holds all of the mode (enum, saved, transitions, the client's mark, crop and backdrop rules); the rest asks it. The modes check went 34 failed before wiring to 40/40 on pixman.
  - Found on the way: a deadlock (what is under the pointer held the layer map's lock while a maximized window's clip asked for the usable area, which takes it again; seen with a debugger, fixed by locking per look).
  - The coordinator's four rulings are in the doc. A request that changes nothing is now answered with one configure (xdg-shell; an older check, finding 8, holds it).
  - A clip is set only when something is cut (an older check saw a maximized window's corners drawn).
- 2026-12-21T01:38Z Found while running the full suite: the painter check B6 (a pool made empty under its piece) failed on this build, 4 of 4, and passed on the old source: the cut pool's zeroes were taken as a piece.
  - Smithay marks a pool's SIGBUS in a thread-local read after our copy; the compiler may move that read above the copy.
  - A compiler fence after the copy (painter.rs) fixes it; B6 then passes (96 and 94 errors). Its own commit.
- 2026-12-21T01:49Z Pushed to kit/t120: 6a805106 (the painter's fence, B6), b6f1091d (T263), 2f70ec93 (the side question's fix, T120). Desktop run 50709922850, one waiter.
  - Local, the final tree: modes 40/40 on both renderers; the full suite passes on both except frame-time checks judged while another agent's container job loaded the build machine;
  - run again quiet, GLES server-framed p95 6.35 and 6.54 ms on the branch against 7.01 and 9.25 ms on 2614d68b, shaped 6.99 and 6.59 against 12.74 and 10.10: no regression.
  - Six windows with one fullscreen: pixman p95 0.36 ms, GLES p95 1.38 ms.
- 2026-12-21T01:50Z Built on kit/t120 (2f70ec93): all of the mode in src/mode.rs; the modes step 40 of 40 on both renderers after 34 failing before the wiring; each row of the table mapped to its check.
  - Found on the way and fixed: a deadlock (a lock on the layer map held while a maximized window's clip asked for the usable area), a covered surface that never got its frame callback on an idle screen,
  - and a painter check that failed by how the build was compiled (the library's SIGBUS mark read before our copy; a compiler fence after the copy).
  - Sent by the coordinator to both outside reviewers (the mode's file, its callers' diff and the design, in a neutral copy); the agent adds the two rows without a check of their own meanwhile.
- 2026-12-21T01:56Z Added the two rows' own checks while the reviews run (src/mode.rs and its callers untouched): R13, acknowledge and commit in each mode change nothing (mode, saved, place by the rules);
  - R15, toplevel destroyed and client gone in each mode, nothing left in the windows report, the mark outliving the toplevel and going with the client.
  - Both pass on pixman and GLES; neither found a fault (R13 first failed on its own wrong expectation: a fullscreen window's smaller buffer is centered, by design).
  - The fence's comment and the README's security notes now name Smithay's Pool::with_data at the pin;
  - the corners' copy in frames.rs reads a client's pool the same way and has no fence yet (proposed after the reviews). Committed ed4249f2, to push once run 50709922850 ends.
- 2026-12-21T01:57Z The security reading is back (13 findings; the correctness reading is still running). The mode's state machine, the isolation between clients, the layers and the locking are found sound.
  - The faults are around the guarantee: the crop and the clip follow the declared geometry and not what the client really draws, so an oversized buffer with a small declared geometry lifts the crop;
  - fullscreen windows prepared before the take-out keep or get fullscreen; a client can leave fullscreen itself between the press and the first motion of the drag and so never be marked;
  - the mark lifts on keys the compositor kept for itself and on modifiers; a refused request redraws and logs each time;
  - the frame, shadow and buttons ignore the crop.
  - Three plain faults: a clamp that panics when the usable area is empty, a proportion that can throw a window far off screen, a framed fullscreen window moved by a decoration change.
  - The fence after the copy is judged incomplete. A fix round follows, each point with its check first.
- 2026-12-21T01:59Z Run 50709922850 (2f70ec93) green. Pushed ed4249f2 (R13, R15 checks; the fence's notes); run 50711066891, one waiter.
- 2026-12-21T02:00Z Both outside readings are back (13 and 17 findings; kept under build/t263/review/).
  - Both find the mode's state machine, the isolation between clients, the layers and the locking sound, and the guarantee leaking where a decision still follows the client's declared geometry or a grant made before the take-out.
  - The coordinator's rulings for the round, by class: (A) one effective rectangle for a restored window whose buffer has not followed, used by everything and lifted only when the real bounding box fits;
  - (B) the mark set from the press on a fullscreen window, demoting every fullscreen grant of that client, lifted only by input really delivered to one of its toplevels;
  - (C) a fullscreen or maximized window's place never changes at a commit, the centering being an offset, and a change of output re-fits both;
  - (D) the plain faults (a clamp on an empty usable area, a window thrown off screen, the default pointer not wired, the overdue timer);
  - (E) what the library keeps for unacknowledged configures, before any bound; (F) fences before and after both copies from a client's pool.
  - Stated as a limit in the design: a client can put a transparent window over the usable area; the remedy for an abusive app is Force Quit.
  - A second reading follows the round; if the mark still leaks then, it is simplified rather than patched a third time. Run 50709922850 on the reviewed commit was green.
- 2026-12-21T02:09Z Run 50711066891 (ed4249f2) passed.
  - Round two: 24 new or changed checks in the modes step written first and seen failing on pixman against the current build (classes A to D: the effective rectangle, the mark, nothing placed at a commit, plain faults);
  - fixes in progress.
- 2026-12-21T02:18Z Round two fixes built: the new checks and the touched steps (layer_first, modes, painter, window_frames, shapes, shape_review) pass on pixman; the full suite is running on both renderers.
- 2026-12-21T02:32Z Round two landed on kit/t120 in four signed commits: f410e19d the checks (24 seen failing first), 4414fd00 F (one guarded pool read), 10f8e5f1 D (covered surfaces' wake-up at their deadline; the default pointer is Smithay's), 7831b6c2 A to D in mode.rs and its callers.
  - Full suite: pixman 0 failed;
  - GLES 2 failed in the full run (a check of the input step still expecting the old take-out place, since updated and passing; one frame time at 35 ms under load, 6.6 ms mean on a quiet re-run).
  - Clippy clean, 9 unit tests pass, the F and D commits type-check alone. Run 50714848065 started.
- 2026-12-21T02:33Z Round two pushed (kit/t120 at 7831b6c2, run 50714848065): 24 new checks written first and failing on the old build;
  - of the readings' findings, all fixed with a check except three shown not to be faults at our pin (the default pointer is already reset by the library when focus leaves a client; requests before the initial configure fold into it, now the design's stated exception; a popup past the crop was already hit first and drawn uncut)
  - and one fixed by reading without a reproduction (the clamp on an empty usable area).
  - Three behavior changes agreed: a client's own move of a maximized or fullscreen window takes it out unmarked; the take-out keeps the pointer's proportion in both axes;
  - the mark lifts only when no grab holds the pointer. Configure storms: the library keeps unacknowledged configures without a bound;
  - the coordinator's ruling is one rule, no further configure while 64 are outstanding and the latest state sent at the next ack, with nobody ended.
  - A second reading by both outside readers follows on the head that includes it.
- 2026-12-21T02:40Z Waiting on the shared build lock: three slots held by other builds (machine load 51), my build queued since 18:37 local.
- 2026-12-21T02:40Z Follow-up after T263 lands (notes, nothing built). The frame to the design (windowFrame.tsx, tokens.md): (1) decorations.rs constants.
  - BAR 28 to 38. FRAME_RADIUS 10 to 18. The lights are 12, 8 apart, the first one's centre 19 from the left and 19 from the top. Each answers presses in a 20 square around it.
  - Simplest: the button piece 20x20 with the light centred, so one rectangle is both drawn and hit: BUTTON_SIDE 20, BUTTON_X 9, BUTTON_STEP 20, BUTTON_Y 9. CAP 12 must become at least the radius, 18, since the caps carry the bar's round top corners.
  - TITLE_INSET 72 still clears the block, which ends at 69. shape.rs CONTROLS_W/H 54x14 become the design's block, 52x12 lights (or 60x20 hit);
  - the shape protocol does not tell the client the size, so its XML does not change. Every BAR user follows the constant (zoomed_rect, placement, take-out).
  - The check file has about a dozen bar numbers written as 28 or y-14/y-20 that must follow.
  - (2) The shadow. SHADOW_REACH_MAX (frames.rs, 48) must hold the window token. The light active shadow is 0 24 80, about 104 below and 56 above;
  - dark active 0 18 41 is about 59; inactive light (shadow-lg) is about 22;
  - inactive dark 0 7 17 is about 24. The painter agent gives the exact maximum. Our nine-slice is symmetric, so its side is 2*(reach+r)+1 px.
  - With reach 104 and r up to RADIUS_MAX 32: 273 px at scale 1 and 545 px at scale 2. That is over the shadow bound of 512x512, which sits in painter.rs bound() and in the text of rouge-painter-v1.xml (line 120).
  - So that limit in the XML has to move; 1024 holds r 32 up to scale 3.7, and a 1024 square ARGB piece is 4 MiB, so the painter's memory section should be re-read.
  - Larger shadows also mean larger damage: re-measure the six-window frame time.
  - (3) Hover. Today the hover look (1) is never sent: bar_prepare picks pressed, normal or inactive.
  - The change: while the pointer is inside the block of the three hit squares, all three get hover (i*4+1), the held one keeps pressed, and hover wins over inactive as on macOS.
  - A change of hover must schedule a redraw itself. Motion over a frame redraws only because the cursor is drawn in software today; a hardware cursor plane would not.
  - (4) Other bounds in the XML.
  - Bar and title pieces are bounded at 128 px tall: a 38 pt bar fits up to scale 3.36 (28 pt fit to 4.57), while the compositor accepts --scale up to 8. Either raise those bounds to 256 or state the largest supported scale.
  - Buttons (128) and corner masks (128) are fine. The radius bound (32) is unchanged.
- 2026-12-21T02:48Z Run 50714848065 (7831b6c2) passed. E, as ruled: three checks written first and seen failing on the unbounded build.
  - The 200-motion resize left 202 outstanding; 201 maximize and unmaximize requests left 201; the take-out storm left 101; and nothing was sent at the ack.
  - Building the bound: mode::configure is now the one way a configure reaches a toplevel.
- 2026-12-21T03:03Z E landed on kit/t120 as 630a1f3c, on top of 7831b6c2. The three storm checks pass, clippy is clean, and the 9 unit tests pass.
  - Full suite on a machine loaded by other builds (load average 38 to 56, 2.5 to 6 free cores): no failure outside timing.
  - Pixman: the frame-time bound once, plus A5, a painter check that waits on a 1.2 s timer. GLES: the four frame-time bounds.
  - The timing steps are re-running for quieter numbers. Run 50718405818 started, with one waiter.
- 2026-12-21T03:17Z Run 50718405818 (630a1f3c) passed. Head for the second reading: 630a1f3c.
  - Locally only the timing bounds failed, all at 2 to 6 free cores (load average 27 to 56 from other builds). E touches no per-frame path.
- 2026-12-21T03:18Z Second reading started (delegated reviewer agent): building the two outside prompts from 630a1f3c.
- 2026-12-21T03:22Z Second reading: both prompts built (mode.rs and grabs.rs whole, the callers' diff, excerpts, the design, the 30 first-round findings with rulings; scrubbed, greps 0 for the project name, user name, /Users/, host names, ids).
  - Astra (correctness) and Neon (security) started from a neutral scratch folder.
- 2026-12-21T03:25Z Second reading: the first launch was stopped after two minutes: run from a folder inside the repository, the correctness harness loaded the repository's agent-instructions file and sent it, with the folder's path, as project instructions (seen in its output).
  - Both relaunched from a neutral temporary folder outside the repository that holds only the prompt; the relaunch loads no project file. Reported to the coordinator.
- 2026-12-21T03:30Z Frame times on 630a1f3c, re-run: pixman passes all four at 1.9 to 2.9 free cores (mean 0.72 to 2.51 ms, p95 at most 4.02 ms against 5.0).
  - GLES is still over its bound: the load average went back to 36-43 within two minutes and left 2.2 to 3.0 free cores (the fullscreen case was UNJUDGED).
  - Will measure GLES again when the machine is quiet; the round-two GLES numbers at 6 to 8 free cores were 6.6 ms mean.
- 2026-12-21T03:37Z Second reading back (each run about 10 min). Correctness reader: 30 old findings mostly fixed, 9 'changed but wrong';
  - 19 new, mostly resize/move grabs against the mode, the crop's lifetime and the configure bound; it declined to look for ways around the mark (not worked around).
  - Security reader: 14 new, three that defeat the guarantee: a popup grab on a fullscreen window blocks the modifier drag; unmapping between the press and the first motion ends the grab unmarked;
  - a window mapped by a marked client takes the keyboard and the next key lifts the mark; plus a second connection is never marked.
  - Each checked against the code and the library at the pin; report to the coordinator.
- 2026-12-21T03:41Z Second outside reading read by the coordinator: the mark still leaks (four ways) and a popup grab blocks the escape.
  - Rulings sent to the compositor's agent as one list: the escape happens at the press, before any client grab;
  - the per-client mark is removed for a flag on the toplevel taken out (lifted only by a pointer press hit-tested onto it) and one global quiet time of 10 s after any take-out;
  - a grab and a mode never overlap; the crop cannot go stale;
  - bounds. Stated limit: an app that returns every ten seconds with a new window or connection is ended with Force Quit (stage 5).
  - A narrow outside reading of the take-out rule only follows; the lows become a follow-up.
  - Also: the reading's first launch was started inside the repository and the first harness sent the instructions file and its working path; stopped after two minutes, rerun from outside the tree;
  - the rule is now in AGENTS.md.
- 2026-12-21T03:42Z Second reading received (coordinator's rulings 1 to 5).
  - Starting rulings 1 and 2: the escape at the press, and the per-client mark replaced by a per-toplevel flag plus a ten-second quiet time after any take-out.
- 2026-12-21T03:53Z Rulings 1 and 2, checks first:
  - nine new or changed checks in the modes step (the escape at the press with an unmap and map before the release, and with a stopped client; a popup grab on the fullscreen window, answering and stopped; keys lift nothing; a popup press lifts nothing and a content press does; the quiet time across another app and a new connection, then after ten seconds; a layer mapped under a still pointer).
  - Seen failing on pixman before the fix: 9 failed.
- 2026-12-21T04:05Z Rulings 1 and 2 committed on kit/t120 (7b50b43d checks, 20171926 the change and the design text). Pixman: the full suite passes (353).
  - Unit tests pass. GLES full suite running; pushing once it is read.
- 2026-12-21T04:08Z Rulings 1 and 2 pushed (7b50b43d, 20171926).
  - Full suite on the build machine: pixman 353 passed, GLES 353 passed with frame times inside bounds (quiet machine: six windows mean 4.96 ms, server-framed 5.48, shaped 5.44, one fullscreen 1.18).
  - Unit tests 9 passed. Workflow run 50725900124 started; one waiter.
  - Starting rulings 3 to 5, checks first.
- 2026-12-21T04:14Z Rulings 3 to 5, checks first:
  - 13 new checks in the modes step (client move and resize refused on a maximized window; the client maximizing during the person's resize; a left-edge resize's last commit after fullscreen; an unmap during a resize; a held final resize configure; maximize after a take-out clears the crop and a press anywhere counts; a commit before the restore is acknowledged lifts no crop; an outward resize lifts the crop; a desync subsurface's own commit lifts it; 200 popup repositions bounded at 64; a take-out from the far corner keeps the pressed point inside; a drag to each edge keeps 40 points on the output).
  - Seen failing before the change: 12 of 13; the far-corner one passed by reading the client's size from the report, rewritten to read the window's (its crop) and seen failing in the next run.
- 2026-12-21T04:22Z Rulings 1 and 2: workflow run 50725900124 passed at 20171926. Told the coordinator.
  - Rulings 3 to 5 built; the touched steps pass on pixman (all 13 new checks; one frame-time p95 over its bound under load, re-measured in the full suite).
- 2026-12-21T04:25Z Outside reading 3 started: the take-out rule (chord press, flag, quiet time) at 20171926 of the compositor branch, by two outside harnesses, each started from an empty folder in the session's scratch folder with the sources inlined.
- 2026-12-21T04:25Z Rulings 1 and 2 are pushed and green on kit/t120 (20171926, run 50725900124, as reported by the compositor agent; the coordinator has not read the run yet). Its two extensions are confirmed: every other fullscreen window is brought out at a take-out, and the chord takes a maximized window out at the press.
  - A narrow outside reading of the take-out rule alone is started (both harnesses, from an empty folder outside the repository).
- 2026-12-21T04:27Z Outside reading 3: prompt of 177 KB (the diff, mode.rs, grabs.rs and state.rs whole, three excerpts), project and task names scrubbed and grepped to zero.
  - Both harnesses started at the same time from empty folders in the session's scratch folder, input closed.
  - First harness's first lines clean: its working folder is the scratch folder, no instructions file loaded.
- 2026-12-21T04:27Z Outside reading 3, first harness: done in about a minute.
  - It declined the adversarial reading, in its words: "I can't conduct the hostile-client vulnerability search or provide attack sequences for defeating input protections or causing compositor failures." and "I did not undertake the adversarial bypass or denial-of-service assessment."
  - Not worked around. It gave one correctness finding (a take-out places the window under the pointer, not at its saved place; low, matches the documented behaviour).
- 2026-12-21T04:28Z Outside reading 3, second harness: its print mode writes nothing until the end, so its own log was read at once instead: workspace is the scratch folder, model Gemini Neon (High), no instructions file loaded.
  - Running; bounded wait 25 minutes.
- 2026-12-21T04:29Z Rulings 3 to 5 committed (c5d09348 checks, 12c47f59 the change and the design text).
  - Full pixman suite: 361 passed; 4 failed, all timing under load from other work (load 14): A5's timer and three frame-time p95s (12.6, 22.5, 13.8 ms against 5 ms).
  - Every functional check passes, the 13 new ones included. GLES running; the timing steps re-run when the machine is quieter.
  - Note on pool_read:
  - read in the IR of a small sample (rustc 1.100 on the build machine), black_box(()) also gave the memory-clobber barrier and the guard was read after it, so the earlier code was not a hole;
  - the comment was wrong.
  - The code now does what the comment said.
- 2026-12-21T04:38Z Rulings 3 to 5 pushed (c5d09348, 12c47f59); workflow run 50729427723, one waiter.
  - Full GLES suite on the build machine: 362 passed, 3 frame-time failures; a re-run of the timing steps still failed on both renderers while another job's zstd held about four of the machine's nine cores.
  - Frame time is judged against the workflow's dedicated runner instead: step 1's run 50725900124 gave pixman 0.86, 1.58, 0.84 and 0.58 ms means and GLES 5.90 and 7.26 ms, and this run is compared against those.
- 2026-12-21T04:38Z Follow-up (the lows not fixed in this round; none holds the landing; for the follow-up task): Astra #10 / N13, a decoration change before map leaves the maximized size stale.
  - Astra #11, zoomed_rect reads the pending decoration while drawing reads the committed one. Astra #12, one decoration request sends two identical configures.
  - Astra #13, the owed-configure flag outlives an unmap (the fix is one line, clearing it at unmap, but its check needs 64 outstanding, an unmap and a map, so it waits).
  - Astra #14, a plain press on the backdrop can send a release with no press. Astra #16, unfullscreen after the window gained a server frame keeps no room for the bar.
  - Astra #18, the windows report gives a frame for a fullscreen decorated window. Astra #19, one extra wake-up after a covered surface's callbacks drain.
  - Closed in this round: Astra #9 (with its check); Neon #14, because the modifier press on a window that is not Normal is now handled ahead of the other-button rule (ruling 1's path), though it has no check of its own.
  - Also noted: a maximized window dragged out by its app's own title bar (unmaximize by drag) is a later piece; client move requests on it are refused for now.
- 2026-12-21T04:39Z Outside reading 3, second harness: done in 9 minutes, read everything, declined nothing; 7 findings.
  - Checked each against the code at the reviewed commit (and the pinned Smithay source, read only): real:
  - (1) the chord's modifier keys reach the focused client before the press, so a fullscreen client can unset_fullscreen (or drop to maximized) at wl_keyboard.modifiers and the press then meets a window that is not fullscreen: no flag, no quiet time, and it goes fullscreen again after;
  - (2) after a take-out the client keeps the keyboard and its key serials, and can grab an output-sized popup on its now-normal window:
  - a chord press on a normal window under a popup grab ends nothing (the escape is only for windows not normal; the drag needs no grab), so pointer and keyboard are held except a press on a top layer;
  - (3) a transparent normal window mapped above a fullscreen one (every map raises) takes the chord press, so the fullscreen window is never taken out.
  - Real but low and outside the rule:
  - a client's resize request on a fullscreen window, ended by the escape, leaves a last-commit state that moves the window taken out to the output's right and bottom edge at its next commit;
  - refocus flags not set on popup destroy and top/left resize commits.
  - Not faults:
  - maximize while flagged, an ordinary window of any size, other windows brought out unflagged (all by design or stated limits);
  - the flag and press time surviving a new toplevel on the same surface (as designed).
  - No deadlock or panic found in the changed code; Smithay holds the grab mutex in every grab callback and in unset, and no path of ours calls the pointer from there.
- 2026-12-21T04:39Z Outside reading 3: prompts, answers and error streams kept in the gitignored review folder of the task; the scratch folders are emptied and removed.
- 2026-12-21T04:40Z The narrow outside reading of the take-out rule (at 20171926), both harnesses from empty folders outside the repository, first lines read: no instructions file loaded, nothing of the project in the prompt.
  - One reader declined the hostile-client reading; that is a refusal and was not worked around.
  - The other found three real ways around the rule, each checked against the code: a client that sees the chord's modifier keys leaves fullscreen just before the press and returns after it; a screen-sized popup grab on a normal window holds pointer and keyboard, and the chord press goes into the popup; a transparent normal window mapped over a fullscreen one takes the chord press.
  - Three lows (a client-started resize of its own fullscreen window, leftover resize state on a reused surface, stale pointer focus after a popup is destroyed). No hang or crash found.
  - Coordinator's ruling: not landed on that head. Third time back from review, so the form changes once instead of three patches: one take-out action that depends on no hit test and no window mode (ends every grab, brings every fullscreen window of the output out, flags the apps concerned in any mode), called first by the chord press and later by the reserved key. Checks first, seen to fail, then the change. No fourth outside round; the coordinator reads the final diff against the three sequences.
- 2026-12-21T04:43Z The narrow reading at 20171926 found three ways around the take-out (N1: the chord's modifier keys reach the client first; N2: a grabbed screen-sized popup on a normal window; N3: a normal window above a fullscreen one takes the chord).
  - Coordinator's ruling: one take-out action that depends on no hit test and no mode, called first by the chord press. Starting: checks for N1, N2 and N3 first.
- 2026-12-21T04:50Z The checks for the narrow reading's N1, N2 and N3 were written first and seen failing on 12c47f59 (pixman, modes step): 9 failures, all as designed.
  - N1, plain and back to maximized: the window is not flagged and fullscreen is granted again.
  - N2: a screen-sized popup grabbed on a fullscreen window (with the Control key's serial), on a normal window, and on a normal window that has stopped reading: the press does not reach us, and the popup stays.
  - N3, with the clients answering and stopped: the fullscreen window stays.
  - The R7 and C14 checks, rewritten for the new rule: a modifier press flags the window it is on, whatever its mode.
  - The change follows: one take_out action (mode.rs), called first by every modifier press; serials recorded at presses only, and forgotten at the action.
- 2026-12-21T04:58Z Workflow run 50729427723 (rulings 3 to 5, at 12c47f59) passed.
  - A correction to an earlier entry: the far-corner check was not re-run on the old binary. The data of the first failing run, (499,399) with a 300x200 crop, shows that the rewritten check fails on the old code.
- 2026-12-21T05:13Z The way out is now one action (the narrow reading's N1 to N3). Pushed 6cdda527 (checks) and 9b5f5985 (the change); workflow run 50733560061, one waiter.
  - On the build machine: all 9 new checks pass on both renderers.
  - Full pixman suite: 0 failed.
  - Full GLES suite: every functional check passes; 4 frame-time checks failed while the Mac host's load average was over 40 from other work (the VM still reported 9 free cores). Frame time is judged on the workflow's runner: rulings 3 to 5's run gave GLES 5.70, 7.10 and 6.42 ms, the same as step 1.
  - Unit tests: 9 passed. Clippy: clean.
  - The probe now keeps a press's serial for grabs, as toolkits do. The security check 'a menu opened with the serial of the click just made' had been passing a release's serial.
- 2026-12-21T05:27Z Workflow run 50733560061 at 9b5f5985 passed, with 0 failed on both renderers. GLES frame times on the runner: 4.96, 6.16, 5.29 and 2.45 ms; pixman: 0.60, 1.15, 0.58 and 0.45 ms. Head for landing: 9b5f5985.
- 2026-12-21T05:29Z checked: Built with checks first: every sequence of maximize, fullscreen and back keeps the saved place and size; a client that never acknowledges;
- 2026-12-21T05:29Z Landed on main (signed, 54089050) from 9b5f5985; run 50733560061 read by the coordinator, green on both renderers.
  - The narrow reading's three findings are closed by one action, take_out in mode.rs, which the coordinator read: it uses no hit test and no window's mode to act; it dismisses the popups of the windows it touches, ends every grab on the seat, forgets every serial a popup grab could use, brings every fullscreen window out, flags those, the keyboard's window and the one under the pointer, and starts the quiet time. Only presses are kept as grab serials. Nine checks, each seen failing on the head before.
  - No fourth outside round, as ruled: the form was changed once after the third reading, and the final diff was read by the coordinator against the three sequences.
  - The lesser findings left are T303.
  - The base system's coordinator has the commit for the image's pin.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
A window can be fullscreen or maximized in our compositor. The compositor's mode is the truth, and one take-out action always leaves fullscreen, whatever the app does.
Read three times by outside reviewers; the coordinator read the final form.
On main as 54089050, and the image's compositor element pins it. The lesser findings were T303.
