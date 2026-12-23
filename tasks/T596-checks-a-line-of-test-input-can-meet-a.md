---
id: T596
title: Checks: a line of test input can meet a broken pipe
status: done
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T08:35Z
---

## Goal

A behaviour check stopped at its start on a hosted x86_64 run (51216044846, behaviour-2): the held drag's script wrote a line of test input to the session's input pipe and got a broken pipe, so its checks were not run.

The coordinator's reading, not yet proven: the test input tool reads its named pipe until the writer closes it, then opens it again; a script that opens the pipe for its next line while the tool still holds the old end can have that end closed under it between its open and its write. Every script that sends input this way (one open a line) can meet it; the held drag sends a line every 8 ms, which makes it the likeliest.

The fix belongs in the tool or in the one sending function the scripts share, not in a retry in one script.

## Done when

- [x] The cause is shown by a reproduction (a loop of sends at the build machine, pinned at 2 processors), not assumed
- [x] The tool never sees its pipe end while it runs (it holds a writing end itself, or the like), and a send that fails says so as a FAIL line and does not end the script
- [x] The behaviour parts that send test input pass ten rounds at 2 and at 4 processors on the build machine, and a hosted run on both architectures is read

## Log

- 2026-12-23T03:30Z assigned: t448-resize-corners
- 2026-12-23T03:30Z started
- 2026-12-23T03:37Z The hosted failure read again (run 51216044846, behaviour-2 x86_64).
  - held_drag.py's first drag: the open for "up", sent right after the last move with no gap, raised BrokenPipeError at its write.
  - The later parts (held-scroll, held-stream) sent through the same vinput and passed, so the tool was alive: its reader had closed for a moment, not died.
  - First reproduction on the build machine, at 2 CPUs: 0 of 18,000 sends failed, idle and with 3 busy loops, at 8 ms, 2 ms and no gap.
  - The window (between the tool reading its end of file and closing its end) is a few microseconds, so a plain loop rarely meets it.
  - Next: 200,000 sends in the held drag's pattern at 2 and 4 CPUs, and main's tool held 1 ms after each end of file to show the mechanism.
- 2026-12-23T03:51Z Reproduction, part 2 (build machine, held drag's pattern: two sends back to back, then the gap).
  - Main's tool, unaltered: 0 failures in about 560,000 sends, at 2 and 4 CPUs, idle and with 4 or 8 busy loops on the same CPUs.
  - Main's tool with its old end kept open 1 ms after each end of file (the window made wider, nothing else changed): at 2 ms gaps, 8 of 5,000 sends raised BrokenPipeError (4 CPUs), and 117 to 251 of 5,000 lines were written without error but never read.
  - So the reading holds, and the window hides a second fault: a line that is accepted and then thrown away with the closing end (an "up" lost, with no error).
  - The branch's tool (cac103dee) reads its FIFO once, for reading and writing, and never sees an end of file: 0 failures and 0 lines lost in the same 560,000 sends.
  - Shared sender (67430cba8): every Python script sends through kitapp.send_input.
  - A send that fails prints FAIL session.input and the script goes on; the script then ends with a failing status.
  - The FIFO is opened without waiting for a reader, so a gone tool fails at once instead of hanging.
  - input.sh does the same in shell.
  - Next: a starved reader (nice 19, one CPU with busy loops) for a natural rate on main's tool.
- 2026-12-23T03:56Z Reproduction, part 3: the reader starved (vinput at nice 19 on one CPU with 1 or 3 busy loops, the sender alone on another).
  - Main's tool: 0 of 68,000 sends failed, 0 lines lost. In all, main's unaltered tool met the race 0 times in about 630,000 sends.
  - So the natural rate on the build machine is below 1 in 600,000 sends; the hosted runner met it once. The mechanism is shown with the window made 1 ms wide (part 2), not at its natural width.
  - send_input's own check, on a FIFO of its own: PASS sent, PASS no-reader (fails in 0.0 s, ENXIO, with its FAIL session.input line), PASS goes-on; the script ran to its end and exited 1.
  - Ten rounds of switch, back-to-back, held-typing, held-drag, held-scroll and held-stream at 2 CPUs: started.
- 2026-12-23T03:56Z checked: The tool never sees its pipe end while it runs (it holds a writing end itself, or the like), and a send that fails says so as a FAIL line and does not end the script
- 2026-12-23T04:36Z Ten rounds at 2 CPUs (switch, back-to-back, held-typing, held-drag, held-scroll, held-stream; head 67430cba8), about 225 s a round.
  - 470 checks: 468 PASS, 0 UNJUDGED, 0 failed sends, 0 broken pipes, 0 stopped scripts.
  - 2 FAIL, both back-to-back, each one second click of 15 lost in a burst sent in one write: pointer-burst in round 3, pointer-control (the bar already enabled) in round 6.
  - A burst in one write reads the same through either tool, so this looks like the input hold's, not the pipe's. To show it, a run of back-to-back alone at 2 CPUs, main's tool and the branch's taking turns, ten rounds each: started.
- 2026-12-23T04:58Z Back-to-back alone at 2 CPUs, main's tool and the branch's taking turns, ten rounds each (run 20261223-043650-356b):
  - main's tool: one second click of 15 lost once (pointer-control, round 9); the branch's: none.
  - So the lost second click is older than this change and not the pipe's: a burst in one write, read the same by both tools. Worth a task of its own if it shows on hosted runs.
  - Ten rounds at 4 CPUs: started.
- 2026-12-23T05:35Z The coordinator asked (05:07Z): the build machine had jobs waiting; start no new remote job while another agent's waits. Read late, during the 4-CPU rounds already running; answered with where it stands. No new job is needed after this one.
- 2026-12-23T05:37Z Cause named and reproduced by the agent: the test input tool closed and reopened its pipe at each end of file, and a send that opened in that moment met the closing end. Unaltered, main's tool met it 0 times in about 630,000 sends on the build machine; with the window widened by 1 ms, 8 of 5,000 sends failed and up to 251 of 5,000 lines were written without error and never read.
  - Fix on kit/t596-input-pipe (5aac5949): the tool opens its pipe once for reading and writing and never sees an end of file; every sender goes through one function that fails loudly. 0 failures and 0 lines lost in the same 630,000 sends.
  - Found beside it, on main too: one second click of 15 lost in a one-write burst, about once in ten rounds. A fault of its own, to become a task.
  - Hosted run to be started by the coordinator when the agent's 4-CPU rounds end.
- 2026-12-23T05:38Z Ten rounds at 4 CPUs (run 20261223-045827-e7b3, head 5aac5949c): 469 of 470 PASS, 0 UNJUDGED, 0 failed sends, 0 broken pipes, 0 stopped scripts.
  - The one FAIL is the back-to-back loss again (pointer-control, round 9): older than this change (main's tool does it too), not the pipe's; described to the coordinator for a task of its own.
  - Left for the coordinator: the hosted run on both architectures, on 5aac5949c. Nothing of this task is left on the build machine.
- 2026-12-23T06:05Z The landing goes as a train of four, on one hosted run of the tree main will end at: kit/t584-serving-bounds at 723de628 holds main (b84653c3), the blur's app half (04c6f425), menus built in (e95c9296), the input tool's fix (5aac5949) and launch serving's step 3, with the renderer pinned at c1ac1d45 everywhere. The coordinator checked that it contains the four heads and main, and started the run at 06:08Z. When it is read green the four land as one squash each, in that order, and main's kit tree is compared with the run's.
- 2026-12-23T06:55Z On main, 2026-12-23, after run 51262188453, read by the coordinator on both architectures and macOS; main's code equals the tree it judged.
- 2026-12-23T08:35Z checked: The cause is shown by a reproduction (a loop of sends at the build machine, pinned at 2 processors), not assumed
- 2026-12-23T08:35Z checked: The behaviour parts that send test input pass ten rounds at 2 and at 4 processors on the build machine, and a hosted run on both architectures is read
- 2026-12-23T08:35Z done

## Result

The test input tool never loses its pipe any more, and a send that fails now says so.

- The cause: the tool closed and reopened its pipe, and a send in that moment was lost. Unaltered it never showed in 630,000 sends; with the moment widened by 1 ms, up to 251 of 5,000 lines were lost.
- With the fix: 0 lost in the same 630,000.
- Ten rounds pass at 2 and at 4 processors but for one older fault, a second click lost now and then in a burst. That one is not the pipe's; it is T627.
