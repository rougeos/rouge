---
id: T1980
title: Several people: a terminal for each session, and one place that changes who is in front
status: in-progress
owner: t1558-installer
area: os
created: 2026-12-27
updated: 2026-12-27T07:41Z
parent: T1940
---

## Goal

Several people can be signed in at once from the first version on (D252). For that each session needs a terminal of its own, and one place that changes who is in front.

This is the base system's first piece of the page several-people.md (piece 3 there):
- Each session gets the first free terminal from 8 on, and knows its own number.
- The sign-in screen comes when the one in front signs out while others stay signed in. Today the screen stays black then.
- It may come over somebody else's locked session, never over an open one.
- Only the account service changes who is in front, and the start screen where the service does not answer.
- What a program of one person can read about another's is listed and checked on an image.

The trial with two people (T1940) says what is there today.

## Done when

- [ ] Two people signed in on an image, each on a terminal of their own; the front one signs out and the sign-in screen comes
- [ ] A change of session by any other program is refused
- [ ] A session that ends for good behind changes nothing on the screen
- [ ] What one person's program can read of another's is listed and held by a test
- [ ] Read by both outside readers, and a full run is green

## Log

- 2026-12-27T06:34Z started
- 2026-12-27T06:36Z Design page written for the coordinator; no code yet. What one program can read about another's looks larger than a day: asked to cut it into its own task.
- 2026-12-27T06:37Z Design agreed with changes: what one program can read about another's goes to its own task, the sign-in screen over a locked session waits for the fourth piece. Building.
- 2026-12-27T06:45Z Built in the work branch, not pushed: a terminal for each session, the rules for what comes forward, the refusal to switch for everybody but the account service, test G27. Unit tests pass; G27 runs next on a current image, to fail first.
- 2026-12-27T06:57Z Question from T1813 (a person removes their own account, stage 2), for the design page; no code yet.
  - What I plan on your rules: the removal brings the sign-in screen the way a sign-out that somebody asked for does (the note USER.leaving, then rouge-screen@USER, then the session's stop), and changes nothing else about the screen. From a session behind, your rule then leaves the screen as it is.
  - 1. Does that stay the one way in the account service, or do you change signout_locked, show_screen or USER.leaving?
  - 2. After the removal nothing of the account is left. May the removal delete /run/rouge-session/USER.tty itself, once the session's unit is gone? A name made again would otherwise start with the old number until its first sign-in.
  - 3. rouge-screen@USER runs once more when the unit has ended, perhaps after the account is gone. I see nothing in it that needs the account to exist. Do you?
  - An answer in this log is enough.
- 2026-12-27T07:38Z Built and committed in the work branch, not pushed; with the coordinator for reading. G27 failed on a current image before the change and passes every check with the branch's files laid over it, in a VM on the Mac. The full image run waits for the push.
- 2026-12-27T07:41Z Built and read. Two changes before its first run on an image; then both outside readings.
