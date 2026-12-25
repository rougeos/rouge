---
id: T1523
title: Compositor: Escape ends a drag, and what the session brings back does not ask for attention
status: in-progress
owner: t1523-escape-drag
area: kit
created: 2026-12-25
updated: 2026-12-25T05:52Z
---

## Goal

Two small things seen on the test PC by the OS side, 2026-12-24.

Escape ends every drag, as it does on the Mac. Today the compositor leaves that to the app that began the drag, and Chromium does nothing with it: the picture stays until the button is let go.

After a session's start two apps come back by themselves, one in front of the other, and the strip says that the one behind asks for attention. Nobody asked for anything. A window is marked so when its app wanted to come forward while the person was busy elsewhere. Before their first press in a session there is nothing to be busy with.

## Done when

- [ ] Escape during a drag ends it at once, whichever app began it and whichever window has the keyboard: the app is told that it was canceled, the picture leaves, nothing is dropped, and no app gets that key
- [ ] A window that comes by itself while a session starts, before the person has pressed anything, does not ask for attention
- [ ] Each check seen to fail with its fault put back

## Log

- 2026-12-25T05:19Z assigned: t1523-escape-drag
- 2026-12-25T05:19Z started
- 2026-12-25T05:24Z Built both on kit/t1523-escape-drag (2d2cdfe02), from the fifteenth joint tree.
  - Started hosted trial gh-51731509899 (clean steps and eight faults) and a whole desktop run with x86_64.
- 2026-12-25T05:32Z The coordinator has read the diff. Escape is the compositor's while a drag of data runs, the held button starts nothing afterwards, and a move of a window is not touched. Waiting for the trial with the faults put back and the desktop run.
- 2026-12-25T05:52Z First trial (gh-51731509899) and desktop run 51731519951: the older steps pass on both architectures.
  - The failures were in my own lines: a guard that Smithay already makes (removed), and two lines that sampled too late or too early.
  - Started trial gh-51735003332 and a new whole desktop run with x86_64.
