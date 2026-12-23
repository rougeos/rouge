---
id: T596
title: Checks: a line of test input can meet a broken pipe
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T03:30Z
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
