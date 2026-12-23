---
id: T588
title: Compositor: one unreadable buffer loses a whole frame on the CPU painter
status: done
owner: blur agent
area: kit
created: 2026-12-23
updated: 2026-12-23T04:17Z
---

## Goal

On the CPU painter, one client can make one whole frame fail for everyone. Found on 2026-12-22 by the blur's agent with a probe, on main and not caused by the blur.

The probe: a window's buffer is attached and drawn, then the file under its shared memory pool is cut to nothing. At the next frame that reads it, the whole output's frame is not drawn ('frames not drawn 1'). The client is then ended with a protocol error, and frames are drawn again.

On the GPU painter nothing is lost: the picture was copied at commit and the pool is not read again.

Not measured yet: a client that reconnects and repeats it, which would lose a frame each time. The laptop and the lab machine draw with the GPU; the CPU painter is what virtual machines and a machine with no working GPU use.

## Done when

- [x] The probe as a check that fails on main: the frame in which a client's buffer cannot be read is still drawn for everyone else, on both painters
- [x] What that client's surface shows in that frame, and that the client is ended as today, written in the README; no frame lost when it reconnects and repeats, measured over a hundred rounds
- [x] The cost of the cure on a frame with nothing wrong: none measurable, with the figures

## Log

- 2026-12-23T00:22Z started
- 2026-12-23T00:23Z Started. Branch kit/t588-unreadable-buffer from main; its first commit e4e9f1989 brings the probe's pool-cut command.
  - Our side, read: on a render error, the headless and screen paths call frame_failed, which draws nothing and retries after a backoff (at least one frame's time); the CPU painter's shrink path falls back to a whole frame at the exact scale first.
  - A read-only look at the library's pixman texture access, shm pool and damage tracker is in the remote line (20261223-002347-017f).
- 2026-12-23T00:30Z The cause, read in the library (jobs 20261223-002347-017f, 20261223-002800-bf89):
  - pixman's texture over a shm buffer wraps the pool's mapping; each draw reads it under the shm SIGBUS guard. A fault ends the client (Bad pool size), nullifies the pool (zeros from then on) and fails the draw; the damage tracker returns the error for the whole frame, and our frame_failed drops it.
  - Once the error is posted the client reads as killed, so its surfaces are no longer alive.
  - The cure (aa126a77f, not pushed yet): frame_failed first drops the windows and layer surfaces of clients that are gone and draws the frame again at once, once; otherwise as before. No copy at commit; nothing on a frame with nothing wrong.
  - The check (56c13f380): 100 rounds of a new client whose buffer is cut after it was drawn; running on the code before the cure: 20261223-002948-4ad6.
- 2026-12-23T00:34Z The check fails on main's code (job 20261223-002948-4ad6, at 56c13f380, before the cure):
  - pixman: 100 rounds, frames not drawn 100, each client ended; FAIL.
  - OpenGL ES: 100 rounds, frames not drawn 0, the clients live on; PASS.
  - The cure aa126a77f is pushed; job 20261223-003401-58b4 runs the check, clippy and the whole headless check on it.
- 2026-12-23T00:34Z checked: The probe as a check that fails on main: the frame in which a client's buffer cannot be read is still drawn for everyone else, on both painters
- 2026-12-23T00:50Z The coordinator, 2026-12-23: parked, by the coordinator's order, behind the blur's cut (T530), which is the owner's first priority and shares the one agent and the one job slot. The agent's first cure did not work: in a hundred rounds on the CPU painter every round still lost its frame, because the client's surfaces still read as alive in the turn its frame fails, so nothing was left out of the redraw. The check that fails is on the branch.
- 2026-12-23T00:50Z Parked by the coordinator; the branch is pushed as it stands (aa126a77f, the check fails on pixman, the cure does not work yet).
  - Job 20261223-003401-58b4: on pixman 100 of 100 frames still lost; the redraw path never ran, because the ended client's surfaces still read as alive when the frame fails.
  - Next, when it comes back: not looking for the dead client at all, but drawing the frame again once in the same turn without the element whose draw failed, as the coordinator suggests.
- 2026-12-23T00:50Z blocked: Parked: the T530 cut goes first (coordinator).
- 2026-12-23T03:43Z Resumed after the T530 app half went to the coordinator (#3541), with the coordinator's hint: a frame that fails on an element's draw is drawn again once in the same turn without that element.
  - Merged origin/main into the branch locally (7c7c6b41b): the check's list keeps unreadable with main's steps; the probe takes main's format rule.
  - The plan: a thin wrapper over the frame's elements notes which one is being drawn; a failed draw leaves its id; the frame is drawn again at once without it, whole (age 0), since the failed attempt may have left part of the target drawn.
  - Job 20261223-034312-62c9 reads the library: where the damage tracker writes its state, the element traits' methods, and the screen path's errors.
- 2026-12-23T03:43Z unblocked
- 2026-12-23T03:52Z The new cure, 51ed2756d (pushed, [skip ci]), on main merged in:
  - Each element of a frame is drawn through a thin wrapper that notes, while its own draw runs, that it is the one being drawn. When the pass fails there, that element leaves the frame and the pass runs again at once, once.
  - Read in the library (jobs 20261223-034312-62c9, 20261223-034658-3443): a failed render drops the damage tracker's state, so the second pass draws the whole output; the screen's compositor resets its buffers on such an error.
  - Both headless painters and both screen paths. The frame log counts these frames (spared); the log line is limited to the first three and each power of two.
  - The first cure (drop the ended client's surfaces) is taken back.
  - Job 20261223-035222-8a28: build, unit cases, clippy, and the unreadable, faults, painter, materials and cursor_pictures steps on both painters.
- 2026-12-23T04:01Z The cure works. Job 20261223-035222-8a28 at 51ed2756d:
  - pixman: 100 rounds, frames not drawn 0, drawn again at once 100, clients ended 100, a frame drawn after each cut 100 of 100. On main's code the same check lost 100 of 100.
  - OpenGL ES: 100 rounds, nothing lost, nothing drawn again, the clients live on (the buffer was uploaded at commit).
  - faults, painter, materials and cursor_pictures on both painters: 350 passed, 0 failed, 0 panics. Unit cases 133 of 133.
  - clippy failed on one thing: the merge brought the probe's pool-cut command from both sides; the duplicate is gone in 1ed5133e5.
  - Job 20261223-040124-779b at 1ed5133e5: clippy, and the unreadable step with the cost of the wrapper on whole frames of eight windows.
- 2026-12-23T04:01Z checked: What that client's surface shows in that frame, and that the client is ended as today, written in the README; no frame lost when it reconnects and repeats, measured over a hundred rounds
- 2026-12-23T04:05Z The cure's cost on a frame with nothing wrong, job 20261223-040124-779b at 1ed5133e5: none measurable.
  - Whole frames of eight windows, medians of 200 each way, taken in turns: as they are 0.094 ms, watched 0.093 ms on the CPU painter; 1.208 and 1.206 ms on OpenGL ES.
  - In the same job: the unreadable step passed again on both painters (pixman 100 of 100 rounds drawn again, none lost); clippy clean; unit cases 133 of 133.
  - fbb973622: the figures in the README, and the step's time (43, 24 s, from the remote machine; the hosted run refreshes it).
- 2026-12-23T04:05Z checked: The cost of the cure on a frame with nothing wrong: none measurable, with the figures
- 2026-12-23T04:06Z The coordinator (#3569) read Watched and draw_sparing and started the hosted desktop run on fbb973622 (51243681119); no outside reading needed. Nothing is pushed while it runs.
  - A docs-only follow-up waits for the run: the step's hosted time in the check's table, and a README line that the screen paths are compiled but drawn by no check until a real screen runs them (written, not committed).
- 2026-12-23T04:06Z The coordinator, 2026-12-23: the fix at fbb97362 read (each element of a frame drawn through a wrapper that notes which one is being drawn; a frame whose draw fails on one element is drawn again at once, once, without it).
  - The agent's remote jobs: on the CPU painter 100 rounds of a client whose buffer is cut lost 0 frames, where main's code lost all 100; nothing changes on the GPU painter; the cost on a frame with nothing wrong is not measurable (0.094 against 0.093 ms, and 1.208 against 1.206 ms).
  - No outside reading: nothing new that a client can ask or learn, the client is ended as before, and the extra work is one pass, once.
  - Not checked by anything: the two real-screen paths, compiled only. Added to the laptop trial's list.
  - Compositor run 51243681119 started on that head; the landing waits for it.
- 2026-12-23T04:16Z Landed on main as 96722a46, 2026-12-23, after the coordinator read desktop run 51243681119 on fbb97362: green; four compositor parts 615, 529, 803 and 733 PASS, the touchpad part 30; 0 FAIL, 0 panics, no failed stage; one frame-time line not judged on a loaded machine.
  - The new check on both painters: 100 rounds of a new client that cuts its buffer short, 0 frames not drawn on the CPU painter (each drawn again at once), a frame drawn after each cut 100 of 100, the compositor lives on.
  - Main had changed nothing under the compositor since the branch's base, so the landed tree is the run's.
  - Still to do: the step's hosted time in the check's table and the README's line that the real-screen paths are compiled but drawn by no check (the agent, a docs change); the real-screen paths at the laptop trial.
- 2026-12-23T04:16Z checked: The probe as a check that fails on main: the frame in which a client's buffer cannot be read is still drawn for everyone else, on both painters
- 2026-12-23T04:16Z Landed on main as 96722a46 by the coordinator (desktop run 51243681119 green; 0 frames lost in 100 rounds on the CPU painter).
  - Docs follow-up on kit/t588-docs, cef32605f, [skip ci]: the step's hosted time read from that run (pixman 38.6 s in part 2, OpenGL ES 21.3 s in part 1), now (39, 21) in the check's table.
  - The README now gives the hosted runner's cost figures too (0.225 against 0.226 ms on the CPU painter, 1.880 against 1.891 ms on OpenGL ES), and says the screen's draw paths are compiled but drawn by no check until a real screen runs them.
- 2026-12-23T04:17Z done

## Result

A client that cuts its buffer short after it was drawn no longer makes the CPU painter lose every frame: the frame is drawn again at once without the element that failed, counted and warned about.

Landed on main as 96722a46, with its hosted times and README notes as 751e6e9e.

Read on desktop run 51243681119: 100 rounds of a new client lose no frame on the CPU painter (100 of 100 before); the GLES painter was never affected; no measurable cost on normal frames.

Not checked by any run: the real-screen draw paths, which take the same cure. They are on the list for the laptop trial.
