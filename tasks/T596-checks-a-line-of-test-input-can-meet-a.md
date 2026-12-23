---
id: T596
title: Checks: a line of test input can meet a broken pipe
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T03:51Z
---

## Goal

A behaviour check stopped at its start on a hosted x86_64 run (51216044846, behaviour-2): the held drag's script wrote a line of test input to the session's input pipe and got a broken pipe, so its checks were not run.

The coordinator's reading, not yet proven: the test input tool reads its named pipe until the writer closes it, then opens it again; a script that opens the pipe for its next line while the tool still holds the old end can have that end closed under it between its open and its write. Every script that sends input this way (one open a line) can meet it; the held drag sends a line every 8 ms, which makes it the likeliest.

The fix belongs in the tool or in the one sending function the scripts share, not in a retry in one script.

## Done when

- [ ] The cause is shown by a reproduction (a loop of sends at the build machine, pinned at 2 processors), not assumed
- [ ] The tool never sees its pipe end while it runs (it holds a writing end itself, or the like), and a send that fails says so as a FAIL line and does not end the script
- [ ] The behaviour parts that send test input pass ten rounds at 2 and at 4 processors on the build machine, and a hosted run on both architectures is read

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
