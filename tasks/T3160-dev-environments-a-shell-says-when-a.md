---
id: T3160
title: Dev environments: a shell says when a command begins and ends (for the activity mark on Terminal's tabs)
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T06:57Z
parent: T3159
---

## Goal

Terminal's tabs are to show when a command runs or an agent works (the owner, 2027-01-01, in T3159). A shell in an environment says nothing of this today.

The program that starts an environment's shells sets up bash, zsh and fish so that they mark the prompt, the start of a command and its end with its result (the usual OSC 133 marks). It writes in none of the person's own start files and works in images that are not ours.

Nothing is polled for it: the marks come with the terminal's own output.

## Done when

- [ ] bash, zsh and fish in each of our three images give the marks, with the person's own start files untouched and still read
- [ ] a shell that is none of these starts as before
- [ ] Terminal shows a command as running and as ended from these marks alone

## Log

- 2027-01-02T00:40Z Held, not begun: Apps is trying whether the switching of bracketed paste, which bash, zsh and fish already do at the prompt, can stand in for the 133 marks, also inside ssh. If it can, this task becomes smaller or is not needed. Waits for that result in T3159.
- 2027-01-02T00:56Z No shell is changed: bash, zsh and fish already show where a command begins and ends, also in a second shell and through ssh (found and recorded in T3159).
  - What is left for this task: a window that attaches to a running session is told again what the program in it last said of itself, so that an agent at work has its mark there too. Today the session's keeper leaves that out.
  - Begun now, for image 47.
- 2027-01-02T00:57Z started
- 2027-01-02T01:03Z Keeper keeps OSC 7501 and 9;4 in the replay, says the last again where output was cut; unit tests running
- 2027-01-02T01:42Z Done on local branch base/session-status, commit a21dc19f44, not pushed: 46 session unit tests and clippy pass, check-sources passes, each repair seen red when taken out. Not compared with the real engine. Waits for the coordinator's reading
- 2027-01-02T01:43Z Built and read: a window that attaches is told again what the program last said of itself, and a state that a prompt or a left full screen ended does not come back. Three small corrections, then it goes into image 47.
- 2027-01-02T01:47Z Second commit ccc5011c8c, not pushed: review points repaired; 48 session tests, clippy and check-sources pass
- 2027-01-02T01:47Z The three corrections are in (local, ccc5011c8c). It waits for image 47, and for Kit's and Terminal's half (T3161, T3159).
- 2027-01-02T01:47Z It goes into image 46 already, as that has not begun its run. Nothing is seen of it before Terminal's mark comes.
- 2027-01-02T06:57Z On main with images 46 and 47 (fa61d2fd1a): a window that attaches to a running session is told again what the program in it last said of itself.
  - Left: Terminal's mark on the tab, seen on an image (T3159, T3161).
