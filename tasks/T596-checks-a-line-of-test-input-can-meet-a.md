---
id: T596
title: Checks: a line of test input can meet a broken pipe
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T03:37Z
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
