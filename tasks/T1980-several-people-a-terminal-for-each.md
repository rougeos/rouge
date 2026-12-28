---
id: T1980
title: Several people: a terminal for each session, and one place that changes who is in front
status: done
owner: t1558-installer
area: os
created: 2026-12-27
updated: 2026-12-27T20:50Z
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

- [x] Two people signed in on an image, each on a terminal of their own; the front one signs out and the sign-in screen comes
- [x] A change of session by any other program is refused
- [x] A session that ends for good behind changes nothing on the screen
- [x] What one person's program can read of another's is listed and held by a test
- [x] Read by both outside readers, and a full run is green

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
- 2026-12-27T08:01Z Pushed to the work branch, run 52078507389. Each session's terminal is now also held by a unit of root's from before the desktop starts.
- 2026-12-27T08:01Z The change is pushed (bf5d9144c, run 52078507389) with what I asked for: a small unit of the system's holds each session's terminal from before the desktop starts. Read and accepted by me; both outside readers have it now.
- 2026-12-27T08:07Z The source check of run 52078507389 is red, and rightly: the new unit's name is missing in the reserved list, and it lacks our own rule that the run folder is read-only.
  - Both are one line each; the next push has them, together with what the outside readers find.
- 2026-12-27T08:12Z Both outside readers have read the change and I have judged their points; the form stays, and the repairs are with its agent.
  - The holder of a terminal is no longer let go at the session's end, but renewed when somebody else gets that terminal.
  - A session that ends while the rules are just being looked at is looked at again; so far that request could be lost.
  - Where the image keeps no text login, the sign-in screen is tried again instead.
  - The text console's own switch keys are off, except on a development image.
  - The test on two people gets the crash of the session in front, once and until it gives up.
- 2026-12-27T08:39Z Review points repaired and pushed (52cdda7f8). The text console's own switch keys are off, except on a development image. G27 passes with the branch's files over the older image; the account service's 26 tests and the screen rules' 23 pass. Not yet built: the new image, G3, G20, G26.
- 2026-12-27T10:19Z Entry by the coordinator; the agent is at work.
  - The review points are repaired in its worktree and tried on a virtual machine; not pushed yet.
  - Run 52082660909 on the version before is red in two tests: how long a sign-out takes when the screen hangs (G20), and how a session starts by default (G3). Both are repeated on a virtual machine on the Mac now.
  - One push follows, with everything in it.
- 2026-12-27T10:30Z Review points repaired and pushed. G27 and G20 pass with the branch's files over the older image; the run of the pushed head (G27, G3, G20, G26) is under way.
- 2026-12-27T10:41Z a6bab9291 read: the repairs and both test changes are right. It joins the eleventh when runs 52095132043 and 52095132039 are green.
- 2026-12-27T11:20Z The run of the pushed head (a6bab9291) is green: base 52095132043, G3, G20, G26 and G27 among its tests, and accounts-root 52095132039. Waiting for the coordinator.
- 2026-12-27T11:21Z Run 52095132043 on a6bab9291 read to its end: 262 checks pass, G3, G20, G26 and G27 among them. Joined to base/joint-11.
- 2026-12-27T11:21Z blocked: the eleventh joint branch's full run and landing
- 2026-12-27T14:12Z checked: Two people signed in on an image, each on a terminal of their own; the front one signs out and the sign-in screen comes
- 2026-12-27T14:12Z checked: A change of session by any other program is refused
- 2026-12-27T14:12Z checked: A session that ends for good behind changes nothing on the screen
- 2026-12-27T14:12Z checked: Read by both outside readers, and a full run is green
- 2026-12-27T14:12Z unblocked
- 2026-12-27T14:12Z On main since 14:00Z with the eleventh joint branch (90c7e62ba). What one person's program can read of another's is T1983's: that item stays open here until its test is there. One race in this work's own test is being repaired (base/g20-wait).
- 2026-12-27T14:41Z G20's one race in the test repaired on base/g20-wait: shown red without the change and green with it, the race made sure in a VM. It joins the next joint branch.
- 2026-12-27T15:46Z blocked: On main. The last item is shown by T1983's test, which is being run.
- 2026-12-27T20:50Z checked: What one person's program can read of another's is listed and held by a test
- 2026-12-27T20:50Z done

## Result

On main. Two people can be signed in, each on a terminal of their own; the text console's own switch keys are off, except on a development image. What an app of one person can learn about another's programs is checked on every image (G28).
