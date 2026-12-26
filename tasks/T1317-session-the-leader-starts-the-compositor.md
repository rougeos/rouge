---
id: T1317
title: Session: the system's own unit runs the compositor, with no leader program
status: done
owner: t1317-leader
area: os
created: 2026-12-24
updated: 2026-12-25T00:08Z
parent: T1306
---

## Goal

The session's system unit, rouge-session@USER.service, runs the compositor itself, in the login session that PAM opens. Today a script leads the session and the compositor is a unit of the person's own service manager.

The lock screen (T1276) needs it: the account service answers only the leader of a session that our own sign-in opened, and the permission to open at a sign-in must reach the compositor and nothing else.

The trial on the test PC on 2026-12-24 settled the form: no program of ours is needed between the two.

What the desktop sees stays the same but for one thing: after a crash the login session is a new one, with a new id. The sign-in screen uses the same unit form later (T1306).

## Done when

- [x] A page of its design: what systemd does for the compositor's unit today, line by line, and who does it afterwards; the form proven on the test PC with Nvidia's driver; agreed by the coordinator before code
- [x] The unit runs the compositor; the leader script and the compositor's unit in the person's manager are gone, and everything that named them follows
- [x] The permission given at the first start arrives in the compositor once, and not after a crash; a start that dies before it is ready uses it up
- [x] G3 to G6 and the limits for sign-in and sign-out pass on it, and sign-in is no slower
- [x] Spec 34 sections 1 to 3 and 5 say how it is now; the desktop's coordinator has agreed what the compositor may rely on

## Log

- 2026-12-24T07:38Z assigned: t1317-leader
- 2026-12-24T07:46Z started
- 2026-12-24T07:46Z Design page: sources read (spec 34, the session's files, the branches of T1223 and T878, T1305 and T1306). Small trials in a build machine (systemd 259, not the image's 261): a marker unit keeps graphical-session.target's rule, and a system unit can run a program in the session's scope with readiness, restarts and a start limit. Writing the page; it weighs a way with no new program beside the decided one.
- 2026-12-24T07:47Z The design page is written and waits for the coordinator's reading; nothing built. It puts first a way with no new program (the session's own system unit runs the compositor), which needs a short trial on the image before it can be chosen, and then the decided Rust leader in full.
- 2026-12-24T07:48Z the coordinator chose the simpler form: the session's own unit runs the compositor; a trial on the test PC decides
- 2026-12-24T08:09Z Trial script for the test PC is written, at build/t1317/trial.sh, with Kit's five conditions in it.
  - Rehearsed in a throwaway machine (systemd 259, a stand-in compositor, no virtual terminals); the machine is deleted.
  - Not run on the test PC. The terminal settings of the unit and the real compositor are not tried yet.
  - Seen in the rehearsal, to be confirmed there: a restart that leaves no session for over 10 s ends the person's manager unless something holds it; a hung compositor at sign-out needs the unit stopped first.
- 2026-12-24T08:17Z reworded the title; it was: Session: the leader starts the compositor itself, in the session's own scope
- 2026-12-24T08:17Z reworded the goal; it was:
  - The session's leader starts the compositor itself, as its child in the logind session's own scope, and starts it again after a crash.
  - Today the leader is a test script, and the compositor is a unit of the person's service manager. The lock screen (T1276) needs two things handed to the compositor and to nothing else: a connection to the account service, and the permission to open at a sign-in. They can only be handed safely from parent to child.
  - What the desktop sees stays the same: READY=1, exit 0 at SIGTERM, WAYLAND_DISPLAY set by the compositor, graphical-session.target active only while it is ready, the third death in a minute ends the session. The sign-in screen uses the same leader later.
- 2026-12-24T08:17Z reworded item 1 of 'Done when'; it was: A page of its design: what systemd does for the compositor's unit today, line by line, and who does it afterwards; agreed by the coordinator before code
- 2026-12-24T08:17Z reworded item 2 of 'Done when'; it was: The leader is a small Rust program with tests; the script and the compositor's unit in the person's manager are gone
- 2026-12-24T08:17Z reworded item 3 of 'Done when'; it was: An open descriptor given at every start and one given only at the first start are shown to arrive in the compositor and nowhere else
- 2026-12-24T08:17Z checked: A page of its design: what systemd does for the compositor's unit today, line by line, and who does it afterwards; the form proven on the test PC with Nvidia's driver; agreed by the coordinator before code
- 2026-12-24T08:17Z The trial ran on the test PC (systemd 261, Nvidia). The form holds, so it is the unit.
  - First run: the compositor died at the moment it was ready. Cause, read in systemd's source: the terminal options TTYReset, TTYVHangup and TTYVTDisallocate are applied again before every helper line of a unit, and the hang-up reaches the compositor. Without them everything passed. They do not go into the unit.
  - A crash: ready again after 1.5 s, everything that follows the session after 1.8 s; today 2.6 s. A running service of the person lived on, and the login session is a new one.
  - The environment, the namespaces and the renderer are the same as today. The sign-in screen's stand-in came forward only at the end, never between restarts.
  - A restart that takes longer than 10 s ends the person's manager, unless something holds it.
  - A sign-out with a compositor that hangs starts it again, unless the unit is stopped first. With that the sign-out takes 0.6 s.
  - The compositor's file at mode 0711 runs and draws the same.
- 2026-12-24T08:21Z Build started on branch base/session-unit, from today's main.
  - A fault in my trial script: the list of weights along the control group in its evidence printed dashes for every level (a shell quoting bug). The one reading of the session scope's weight (900) was right; today's weights will be read again in a VM.
  - The sign-out's stop goes into rouge-accounts signout, after T1223's word to the compositor and before the first signal.
- 2026-12-24T08:28Z The change is committed on base/session-unit (not pushed): the unit and its two root commands, the marker, the sign-out's stop, the tests G3, G5, G6, G8 and F16, and spec 34 and 32 as a proposal.
  - main is merged, with the Trash; T1223 is not on main yet, and the sign-out's stop goes after its word when it lands.
  - Making a VM on the Mac from the last green image, to try it before the push.
- 2026-12-24T08:35Z T1223 (base/signout-word) changes the sign-out here: in own.rs signout_locked, tell_compositor(uid) runs just before procs::end_programs.
  - It starts rouge-accounts-ending@UID.service (1 s at most, only if the compositor's socket is there) and never stops the sign-out; the reply gains told_seconds and end_programs_seconds.
- 2026-12-24T09:01Z Two points from others, for whoever lands second.
  - ExecStopPost also takes XDG_SESSION_ID out of the person's manager's environment, beside WAYLAND_DISPLAY: the compositor of T1324 puts it there.
  - T1335's new test G19 (os/tests/compositor-guest.py) reads the compositor's pid and StateDirectory from the person's unit rouge-compositor.service. With this task's system unit it must read rouge-session@USER.service instead.
- 2026-12-24T09:07Z Tried in a VM on the Mac (last green image, the branch's files over it), then pushed base/session-unit for one full run.
  - Checked: start, new session id after a crash, a person's own service lives on, the manager survives a 13 s gap, the third death and three failed or hanging starts (53 s) end at the limit, the permission file is gone, anvil through the tool.
  - Times, unit against today, on the VM: start 2.6-2.7 s against 2.9-3.8 s; crash to ready 3.3 s against 3.3-3.5 s; stop 1.7 s against 2.0 s; sign-out 0.3 s against 0.4-0.5 s.
  - One change from the decisions: the sign-out orders the unit's stop and does not wait for it. Waited for, it cost 1.5 s more, the compositor's own wait for the desktop's parts.
  - The compositor of T1324 needs nothing more: the end hook already takes XDG_SESSION_ID out of the manager.
- 2026-12-24T09:10Z The change is read by the coordinator (unit, hooks, session tool, account service, tests) and is as agreed. Both outside readings are running, since a sign-out changes in the account service. It lands on its run and on those two.
- 2026-12-24T09:22Z Both outside readings are done and judged by the coordinator. Eleven small points go in with the next push: the start limit's length, the time limits of the two hooks, two lines of the account service. The form stays as it is.
- 2026-12-24T09:28Z Both readings' points are made locally and tried in the VM (not pushed).
  - Found while trying: the permission file does not reach the compositor in the pushed unit, because OpenFile= does not expand the user's name in its path. The choice of fix is with the coordinator.
- 2026-12-24T09:30Z The permission to open is now the unit's credential 'permit', 'none' when there is no file: tried in the VM (first start, after a kill, a start with no file). Waiting for run 51552035649 to end, then one push.
- 2026-12-24T18:32Z Causes of the red graphics job, found in the VM:
  - G5 (j): the permission file's path was not expanded. Now the unit's credential.
  - G8 and the stop: the compositor was stopped before the session's target, so Files ended on a lost display and counted as failed. The unit now takes the target down first (ExecStop=).
  - G8 to G17: the test made a link in a folder it no longer made.
  - G7's launcher step: a PAM session gets CAP_WAKE_ALARM; Files, in the person's manager, may then not look at the process that asks it to open, and refuses. The unit now removes it (CapabilityBoundingSet=), and G3 checks that the session's processes hold no capability.
- 2026-12-24T18:57Z Waiting for the arm64 image of main's run 51640776557 (the new desktop pin), to run G3 and G7 to G19 on it before the push.
- 2026-12-24T19:39Z Where it stands: the causes are fixed and committed on the branch, not pushed. G3 and G5 pass on the older image but for the two GTK text-size checks, which it predates; G8 to G13, G15 and G17 pass. G7, G14, G18 and G19 are to be judged on main's image of the new pin, expected about 20:00Z.
- 2026-12-24T20:18Z In the VM on main's image of the new pin, with the branch laid over it: G7 to G19 pass, the launcher step 10 times in a row. G3 to G5 running.
- 2026-12-24T20:22Z G3 to G5 and G7 to G19 green in the VM on main's new image (one G3 check counts the unit file that only main's image still has). Pushed e4cdea43d, full run 51660795163 started.
- 2026-12-24T20:23Z The OS coordinator stopped run 51660795163 a minute after its start: main saves the new kernel within minutes, and the same run started after that takes it ready-made instead of building it for an hour and a half. It is started again, unchanged, as soon as main has it.
- 2026-12-24T21:46Z Run 51660795163: 241 pass, 6 recorded, 1 fail; G1 to G19 pass (G4 recorded).
  - The fail is LV3, the session's end alone: it waited 22 s for the person's manager to stop, which now stays 60 s after the last session (50-rouge-session.conf).
  - The test now waits up to 90 s and passes in the VM. Committed on the branch, not pushed.
- 2026-12-24T21:55Z Main and the twelfth desktop build merged into the branch locally (not pushed).
  - The second O12 is now O31.
  - A target that will not end is waited for once: stopping the unit takes 8.65 s, was 15.7 s.
  - Left for the full run: the lock checks and the GTK size checks of G3, and G7 to G19 on the new pin.
- 2026-12-24T22:12Z The coordinator read what changed since its last reading (61b0e657e to bc86d599c): accepted. A desktop that will not end is waited for once, not twice; the start option and the lock's check stand on the unit. Left: the full run 51676028811.
- 2026-12-24T23:18Z The full run 51676028811 of bc86d599c ended red: 211 pass, 8 fail, 6 recorded. G3 and G5 to G19 pass, G4 recorded. Red is the accounts CT job alone.
  - LK1 to LK6 (the lock screen's password check, T1305): the test's stand-in begins a session for an account whose folder is closed, which this branch refuses (a session begins only in an open folder), so it ends at once. A test to adapt, not a fault of the check.
  - HC7: the sign-out waited 5.2 s for the account's lock behind the password checks, over the 5 s limit by 0.3 s. Not yet compared with a run of main that has T1305.
- 2026-12-24T23:20Z The full run on bc86d599c (51676028811) is read by the coordinator: 211 pass, 6 recorded, 8 red, all in one group of the accounts tests; the sessions' own tests (G3 to G6) and everything else pass.
  - LK1 to LK6: the test begins sessions for accounts whose folders are closed, which this change refuses, rightly. The test follows; one case uses the image's own rule.
  - HC7: a sign-out took 5.3 s against 5 because two password tries for the same account were waiting before it. That order is on main since T1178 and is not of this change; it is repaired with T1482.
  - The landing rests on this run and one more of the accounts tests.
- 2026-12-24T23:25Z The corrected tests (701cd2306) are read by the coordinator and accepted: the rule is set aside only where a folder is closed, and one case begins its session by the image's own file. It is pushed when the agent has tried it in a virtual machine.
- 2026-12-24T23:30Z The lock check's test is repaired (its stand-ins begin on a closed folder with the account line set aside, and lk1 once more on an open one with the image's own file); LK1 to LK6 pass in a VM on the image of run 51676028811. origin/main is merged in and the branch pushed, head 701cd2306: run 51686614797, the accounts jobs alone.
- 2026-12-24T23:54Z The last run of the accounts tests is under way (51686614797): the image is built, its ten groups are running.
  - The merge onto today's main is prepared: no conflict, and every local check passes on it. It lands when the run is read.
- 2026-12-25T00:07Z checked: The unit runs the compositor; the leader script and the compositor's unit in the person's manager are gone, and everything that named them follows
- 2026-12-25T00:07Z checked: The permission given at the first start arrives in the compositor once, and not after a crash; a start that dies before it is ready uses it up
- 2026-12-25T00:07Z checked: G3 to G6 and the limits for sign-in and sign-out pass on it, and sign-in is no slower
- 2026-12-25T00:07Z checked: Spec 34 sections 1 to 3 and 5 say how it is now; the desktop's coordinator has agreed what the compositor may rely on
- 2026-12-25T00:07Z done
- 2026-12-25T00:08Z Run 51686614797 (accounts jobs on 701cd2306) is green: all ten groups and the verdict.

## Result

On main. The session's system unit runs the compositor itself, in the login session that PAM opens; the script that led the session and the unit in the person's service manager are gone.

- The permission to open the screen without a password reaches the compositor once, at its first start, and not after a crash.
- The last run of the accounts tests is green (51686614797: 142 pass, 2 recorded), after a full run whose only red ones were in those tests (51676028811). On the test PC it held in several starts, with the sign-in screen behind it.
- A signed-in person's sign-out took 0.17 s in the test, a sign-out behind 26 wrong passwords 1.9 s.
