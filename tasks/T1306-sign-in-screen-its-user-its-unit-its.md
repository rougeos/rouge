---
id: T1306
title: Sign-in screen: its user, its unit, its helper, and the handover between sessions
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T21:57Z
parent: T1276
---

## Goal

The computer starts to a sign-in screen, and comes back to it after a sign-out or a crash of the session, with no text console in between.

The base's half: the system user rouge-greeter, its unit on terminal 1, and a small root helper that signs a person in and starts the session. The screen itself is the desktop's.

The switch between terminals happens only once the next picture is ready. A sign-out starts the sign-in screen first and waits for it, 2 seconds at most. A restart, a shutdown and a forced sign-out do not wait.

Design: desktop/compositor/docs/proposals/lock-and-sign-in.md, section 3. It follows the desktop's trial (its step 0).

## Done when

- [ ] The test image starts to a screen that takes a password, and the desktop comes
- [ ] Killed ten times, the screen is back each time; a session that crashes past its limit leads back to it
- [ ] Only rouge-greeter can open the helper's socket
- [ ] No console is seen between two sessions, in the lab's capture too
- [ ] The list of accounts says who signed in last and what a sign-out could not save
- [ ] The time to the screen has a limit in the image's tests (T1136); a sign-out keeps its own
- [ ] Spec 34 section 6 says what is built; both outside harnesses have read it

## Log

- 2026-12-24T07:36Z After the outside readings of T1276's page, settled with the kit coordinator:
  - The session's leader, a small program of ours in place of the test script, starts the compositor as its child in the session's scope, and again after a crash (three in a minute, as now). It brings graphical-session.target up and down. A unit of the person's manager can be changed by the person's programs, so nothing secret may pass through it. Spec 34 section 3 changes with this.
  - At the first start only, the leader hands over a permission to open: used once, good for a short time, gone at a sleep or a lock.
  - One helper that stays and takes one sign-in at a time. Limits: 10 s from the folder being open to ready, 3 s from the switch to the first shown frame; past either it ends the session, brings the greeter to the front and says which step failed.
  - Terminals: one of a small fixed set from 8 on, brought forward through logind by the session's id. The greeter stays on 1, and restarts with pauses that grow to 10 s.
- 2026-12-24T07:37Z The compositor's folder for the windows' places (T426 step 1, StateDirectory= in its unit) is made by the leader once the leader starts the compositor: private to the person, in the account's state folder.
- 2026-12-24T07:48Z Simpler form chosen for the leader (T1317), if a trial on the test PC holds: the session's own system unit runs the compositor itself, with no program of ours in between. The compositor is then the session's leader; it opens the connection to the account service, and gets the permission to open as a file from systemd at the first start only. The sign-in screen is the same unit with another user.
- 2026-12-24T07:52Z The trial of two compositors changing places (T1276, step 0) ran on the test PC. The change is clean once both are ready. It waits for a change in the compositor: it sets up the screen only when it first comes to the front. Whoever ends a session has to bring the sign-in screen forward, since nothing switches back by itself.
- 2026-12-24T09:05Z The desktop's half works on the test PC's real card (T1324, build a84738fc3, two runs): a second compositor gets ready behind the first, and its picture is on the screen right after a switch, with no moment of nobody's picture in 24.
  - A few switches took longer. T1324's log says why: the input devices of the switch before were still being closed.
  - The keyboard answers after the picture. The desktop's side has a proposal for that.
  - This task follows when T1324 is in a pin and T1317's unit is on main.
- 2026-12-24T09:22Z From the reading of T1317, for this task:
  - Whoever writes the permission file removes it when the session's unit never started.
  - The unit brings terminal 8 forward at its first start only, and terminal 1 comes forward only when the session's own terminal was in front, once two sessions can exist.
  - The keyboard answering with the first picture is a task of Kit's, after this one.
- 2026-12-24T09:29Z The permission to open reaches the compositor as the credential "permit" of its unit (T1317), and is the word "none" at every later start. The writer puts the file at /run/rouge-session/NAME.permit, root's, before the unit's start.
- 2026-12-24T09:33Z Agreed with t1276-lock-signin: the permission is the word "none", or one decimal number, the moment until which it is good in microseconds of CLOCK_BOOTTIME (now + 15 s, written once the folder is open). From the pin with step 1b on, the test image's own start line needs `--start open`, in the same change as that pin.
- 2026-12-24T18:33Z From T1317, for the sign-in screen's unit: it has a PAM session too, so it takes the same line for its capabilities as the session's unit, and a test checks that no process of its session holds one.
  - pam_systemd's own option for this is not used: with a leading ~ it gives the opposite of what one expects (tried in a VM).
- 2026-12-24T21:57Z started
