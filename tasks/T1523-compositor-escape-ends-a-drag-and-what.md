---
id: T1523
title: Compositor: Escape ends a drag, and what the session brings back does not ask for attention
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T10:25Z
---

## Goal

Two small things seen on the test PC by the OS side, 2026-12-24.

Escape ends every drag, as it does on the Mac. Today the compositor leaves that to the app that began the drag, and Chromium does nothing with it: the picture stays until the button is let go.

After a session's start two apps come back by themselves, one in front of the other, and the strip says that the one behind asks for attention. Nobody asked for anything. A window is marked so when its app wanted to come forward while the person was busy elsewhere. Before their first press in a session there is nothing to be busy with.

## Done when

- [x] Escape during a drag ends it at once, whichever app began it and whichever window has the keyboard: the app is told that it was canceled, the picture leaves, nothing is dropped, and no app gets that key
- [x] A window that comes by itself while a session starts, before the person has pressed anything, does not ask for attention
- [x] Each check seen to fail with its fault put back

## Log

- 2026-12-25T05:19Z assigned: t1523-escape-drag
- 2026-12-25T05:19Z started
- 2026-12-25T05:24Z Built both on kit/t1523-escape-drag (2d2cdfe02), from the fifteenth joint tree.
  - Started hosted trial gh-51731509899 (clean steps and eight faults) and a whole desktop run with x86_64.
- 2026-12-25T05:32Z The coordinator has read the diff. Escape is the compositor's while a drag of data runs, the held button starts nothing afterwards, and a move of a window is not touched. Waiting for the trial with the faults put back and the desktop run.
- 2026-12-25T05:52Z First trial (gh-51731509899) and desktop run 51731519951: the older steps pass on both architectures.
  - The failures were in my own lines: a guard that Smithay already makes (removed), and two lines that sampled too late or too early.
  - Started trial gh-51735003332 and a new whole desktop run with x86_64.
- 2026-12-25T06:37Z Ready to land: kit/t1523-escape-drag at 295d50622, main merged in.
  - Whole desktop run 51738296028 (arm64 and x86_64) green: every compositor part PASS, 0 failed, 0 unjudged.
  - Eight faults seen caught: seven in trial gh-51735003332, the eighth (another drag) in gh-51738292590.
- 2026-12-25T06:37Z checked: Escape during a drag ends it at once, whichever app began it and whichever window has the keyboard: the app is told that it was canceled, the picture leaves, nothing is dropped, and no app gets that key
- 2026-12-25T06:37Z checked: A window that comes by itself while a session starts, before the person has pressed anything, does not ask for attention
- 2026-12-25T06:37Z checked: Each check seen to fail with its fault put back
- 2026-12-25T06:37Z assigned: kit-coordinator
- 2026-12-25T06:37Z Accepted by the coordinator at 295d50622: the diff read whole, and run 51738296028 read job by job (6,260 checks on each processor type, none failed, none unjudged).
  - The red lines of the first runs were the new checks' own faults, not the behavior.
  - Known and left as it was: where an app ends its own drag, the button held then is let go to the window under the pointer. Escape while a window is moved goes to the app.
  - It is in the next joint build (kit/joint-q).
- 2026-12-25T07:09Z The joint framework run of the sixteenth build (51740834748) was red in one part, and rightly so.
  - The check of the session's start opens a window that nobody asked for and expects it to be marked as asking for attention. Since this change nothing is marked before the person's first press or key, and that check pressed nothing.
  - It now presses one key first, as a person would have by then. The change is in this task's commit; the whole framework run goes again on the exact tree that is to land. The desktop's folder is the same as in the run that was read green.
- 2026-12-25T07:51Z done
- 2026-12-25T10:25Z Looked at on the test PC by the OS side, on main's own image (b270bda2b): a link dragged out of Chromium over the desktop, and Escape. Its picture is gone while the button is still held, and letting go afterwards does nothing. So a real browser on a real screen is shown now.

## Result

On main in 163a32f08: Escape ends a drag at once, nothing is dropped, and no app gets the key. A window that comes by itself before the person has pressed anything does not ask for attention; kit run 51744978387 and desktop run 51740838218, read job by job.
Not shown: a real browser or another toolkit, and a real screen. Escape while a window is moved goes to the app, as before.
