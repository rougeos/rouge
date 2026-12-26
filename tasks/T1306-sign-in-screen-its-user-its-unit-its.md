---
id: T1306
title: Sign-in screen: its user, its unit, its helper, and the handover between sessions
status: done
owner: t1317-leader
area: os
created: 2026-12-24
updated: 2026-12-26T19:01Z
parent: T1276
---

## Goal

The computer starts to a sign-in screen, and comes back to it after a sign-out or a crash of the session, with no text console in between.

The base's half: the system user rouge-greeter, its unit on terminal 1, and a small root helper that signs a person in and starts the session. The screen itself is the desktop's.

The switch between terminals happens only once the next picture is ready. A sign-out starts the sign-in screen first and waits for it, 2 seconds at most. A restart, a shutdown and a forced sign-out do not wait.

Design: desktop/compositor/docs/proposals/lock-and-sign-in.md, section 3. It follows the desktop's trial (its step 0).

## Done when

- [x] The test image starts to a screen that takes a password, and the desktop comes
- [x] Killed ten times, the screen is back each time; a session that crashes past its limit leads back to it
- [x] Only rouge-greeter can open the helper's socket
- [x] No console is seen between two sessions, in the lab's capture too
- [x] The list of accounts says who signed in last and what a sign-out could not save
- [x] The time to the screen has a limit in the image's tests (T1136); a sign-out keeps its own
- [x] Spec 34 section 6 says what is built; both outside harnesses have read it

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
- 2026-12-24T22:13Z Design page written for the coordinator to read, after a trial in a VM: a greeter's session on terminal 1 and a person's session getting ready behind it both work, and the switch shows its first frame 42 ms after the order. No code yet.
- 2026-12-24T22:13Z assigned: t1317-leader
- 2026-12-24T22:14Z The design is read and accepted, with four changes: the screen is started by the graphics card's arrival, so that it does not make the start wait (T1495); one unit brings it to the front, for a sign-out and for a crash alike; an account that is already open; the text login only where the screen cannot come.
  - Seven questions are with the desktop's side. The account service's part is built first, locally.
  - Both outside harnesses read the helper before it merges.
- 2026-12-24T22:20Z Design page: the coordinator's four points and Kit's answers are in it. Tried in a VM: a machine with only the firmware's framebuffer gets no screen device today, because the module for it is never loaded; loaded by hand, the sign-in screen draws on it by software.
- 2026-12-24T22:20Z The case of a machine whose card has no driver stays in this task (coordinator): a VM with only the firmware's framebuffer comes to the sign-in screen. Added to the design's tests.
- 2026-12-24T22:29Z Step 1 is on the local branch base/greeter (not pushed): the framed sign-in with its reasons, the note per account, both in the list. Unit tests pass for the new parts, and the new check O32's requests answer as written against the service in a VM. The note of a sign-out that could not save is not yet tried end to end.
- 2026-12-24T22:32Z Step 1 reviewed and accepted with two changes, both committed: the note is written while the account is held, and the check reads the list after a sign-out that says data may be lost and after the next sign-in (answered as written in a VM). Spec 26 gets the notes folder with the merge's spec part.
- 2026-12-24T22:39Z Step 2 is on the local branch base/greeter (not pushed): the greeter's unit and user, one script and its three units for what is on the screen, the card rule and the timer, the session's unit without chvt. In a VM, laid over a running image: the greeter comes forward at a session's end, stays behind another person's session and a text login, gives way to the text login when it never comes, and comes up on the firmware's framebuffer through the late unit. Not tried: a real start with the rule and the timer. The test PC reading is written up in build/t1306/lab.md.
- 2026-12-24T22:41Z base/greeter is pushed at d1d543dff with no run: the start's changes (T1495) merged in and the test image's greeter on, for the reading on the test PC. The text login's condition and its order after the account service both apply, seen in a VM. Next: the helper.
- 2026-12-24T22:42Z Steps 1 and 2 are read by the coordinator and accepted (base/greeter, d1d543dff): the account service's part, the screen's unit and the one script that decides what is on the screen. An image for the test PC is being built (run 51680226286), to see the start on real hardware. The helper (step 3) is being written.
- 2026-12-24T22:48Z Step 3, the helper, is committed on base/greeter (local, after the pushed head). Tried in a VM with scripts in place of the two compositors: a sign-in through to the frame, a wrong password, no frame, never ready, a try taken back, and a folder open before the try all end as designed; a stranger is refused; the password is in no journal. It waits on Kit's compositor for the real words.
- 2026-12-24T22:49Z The helper (step 3) is read in full by the coordinator: accepted, with four small changes.
  - After a failed start the sign-in screen comes back first, and the rest is undone behind it.
  - The list goes on looking until every account is closed, so that "not everything was saved" is shown.
  - The password is let go as soon as the account service has answered.
  - A new try right after one that was taken back waits a moment and is not refused.
- 2026-12-24T22:52Z Step 3's four review changes and step 4 (the sign-out's wait) are committed on base/greeter, local. In a VM: a sign-out from the session in front shows the screen's terminal after about 0.1 s and takes 0.34 s; with the screen's unit hanging it takes 2.25 s. A list opened before a sign-out that could not save ends with that account marked.
- 2026-12-24T22:53Z The helper's four changes (65365b174) and step 4, what a sign-out waits for (5c64120d0), are read by the coordinator and accepted. Step 5, the test image's switch and the tests, is the last one before the outside readings.
- 2026-12-24T23:07Z Step 5 is committed on base/greeter, local: no sign-in screen with a developer key or in the tests' machines, and a new test G20 for the screen and its helper. Its guest checks all pass in a VM with today's pieces laid over a running image; G20 itself has not run on a built image. Not written yet: real keys and reading the screen's state, which wait for Kit's sign-in mode.
- 2026-12-24T23:08Z Steps 3 to 5 are read by the coordinator and accepted, with one change: in the test image the sign-in screen comes only where a machine asks for it, until it can take a password.
  - Otherwise a new disk without a developer's key would come up at a screen that lets nobody in, and lose the text login that is its only way in.
  - The test of the sign-in screen (G20) has not run on a built image yet: the branch's next full run is its first, after T1317 is on main.
- 2026-12-24T23:15Z For later, on this task's list: when Kit's sign-in mode is in the image, the TEST image shows the sign-in screen by default (today only where the credential rouge.test.greeter asks for it), and a disk with no developer key then needs another way in than the console.
- 2026-12-24T23:20Z From the desktop (T1511, in its fifteenth build, not on main yet), for the units here:
  - When the card it draws on goes away, the compositor ends within about 0.1 s. A start with no card at all waits up to 10 s for one.
  - So the start's time limit in both units needs room for those 10 s beside the start itself: 20 s, with the image that has that build.
  - To look at then: the virtual machine with only the firmware's framebuffer, where the fault was first seen.
- 2026-12-24T23:33Z On base/greeter, local: the sign-in screen now comes only where the credential rouge.test.greeter asks for it (tried in a VM with the file on the ESP: with it no text login at once, without it as before); the session and the sign-in screen have 20 s to start, the session's three starts counted within 105 s.
- 2026-12-24T23:40Z Correction to what was found on 22:20Z: in the x86_64 kernel the driver for the firmware's framebuffer is built in, and the test PC has that screen device from the first second. Only the 64-bit ARM image has it as a module that nothing loads. The rule and the timer here cover both: the framebuffer's device does not start the sign-in screen by itself, the timer does.
- 2026-12-24T23:46Z On the test PC (an image of this branch), three starts, a session and a sign-out, with pictures of the display.
  - The graphics card is announced and the sign-in screen (for now the cover with the lock) follows it directly. Nothing stands still in between, which was the open question.
  - A session comes up over it. When the session ends, the sign-in screen is in front again at once.
  - Two savings for its own start are with the agent: no sound programs for that user, and no measurement of that user into the security chip.
- 2026-12-24T23:46Z The first outside reading (Gemini) is done and sorted by the coordinator against the code.
  - The helper becomes a part of the account service: fewer units, one copy of the password less, less code to protect. The words to the sign-in screen stay the same.
  - Taken besides: a try that is cut short is undone at the service's next start; the settled state of a session is waited for; the note of what was not saved is written earlier; one lock for the script that decides what is on the screen; and eight points on the tests.
  - Six points are not taken, with the reason given to the agent.
  - The second reading comes on the finished form.
- 2026-12-25T00:00Z The first outside reading's rulings are in, local (813df79a6): the account service answers the sign-in screen itself on a socket of its own, the helper's units and the framed sign-in are gone, a try left under way is undone at the service's start. G20's guest phases pass in a local VM with the new binary and units laid over an image: 31 checks. Not run on a built image.
- 2026-12-25T00:01Z The first reading's changes are written and read by the coordinator (813df79a6, local): the account service answers the sign-in screen itself, and the two units of the helper are gone.
  - One point goes back: at a sign-out the sign-in screen must be in front before the session ends, so that no empty terminal shows in between.
  - Not run as an image yet: that is one full run, after T1317 is on main.
- 2026-12-25T00:17Z Pushed base/greeter at 5ae4c15e4 (main with T1317 merged in): full run 51692522180, the first with G20 and O32 on a built image. A sign-out puts the sign-in screen in front before the session goes, as before the review.
- 2026-12-25T00:18Z The sign-out's order is right again (013a18d84, read by the coordinator): the sign-in screen is in front before the session ends, and a test fails if that order breaks.
  - First full run on a built image: 51692522180.
- 2026-12-25T01:36Z Full run 51692522180 is red on three things, all this task's. O32's new guest part asked for an account the run had wiped. G20's firmware-framebuffer boot ran a loop whose exit ended the test's login shell (so PT-play failed with it). G6: the session unit no longer switches to terminal 8 before the compositor, and anvil starts only in front. Fixes are local; checking on the run's own image before a push.
- 2026-12-25T01:36Z The first full run with the sign-in screen on a built image (51692522180) is read: everything passed but three things, each with its cause known.
  - Two are faults of the new tests: an account that an earlier test had wiped, and a loop that closed the test's own login.
  - One is a test compositor that can only start in front, which the branch no longer brought to the front.
  - The repairs go out with the groups they touch; the next full run comes after the second outside reading.
- 2026-12-25T02:05Z The run's three faults are repaired (095a14d3a). Tried on the run's own image in a local VM: G20 passes whole, both boots, 164 s; anvil starts, is restarted after a kill and stops through rouge-session, then ours starts. Its last picture had failed too: the test's stand-in compositor was still running when it was taken. Pushed with main merged, for the accounts tests and the graphics and play groups.
- 2026-12-25T02:06Z The repairs (095a14d3a) are read by the coordinator and accepted; pushed with main in them as 2c820089c, run 51706485172 with the accounts tests and the graphics and play groups.
  - Gemini reads the account service's part and the screen's units a second time, in the form they have now.
- 2026-12-25T02:17Z The second outside reading (Gemini) of the form it has now is in and checked against the code by the coordinator: seven small points taken, written locally.
  - They are pushed once, with what the other outside reading brings (T1487), and then comes the full run.
- 2026-12-25T02:17Z To settle before the sign-in screen goes into the product image: what a person sees when it can never start (a graphics driver that fails for good). The test image falls back to root's text login; the product has none.
  - The units name T074 for the product image; that task is done, so their comments are to name this one.
- 2026-12-25T02:45Z Points of the second outside reading are in, local (33fc8b4e9), not pushed: waits for the other reading (T1487), then one push and the full run.
- 2026-12-25T02:46Z The second reading's points are in 33fc8b4e9, read whole and accepted by the coordinator; not pushed.
  - It goes up once, together with what the reading that waits for T1487 brings.
- 2026-12-25T02:54Z Run 51706485172 (2c820089c) is green: 183 pass, 4 recorded, G20 in 141 s, the play job 14.7 min. The first run of G20, O32 and G6 as repaired on a built image.
- 2026-12-25T02:54Z Run 51706485172 on 2c820089c, counted by the coordinator: 163 tests pass, 3 recorded as on main, none failed; G20's pictures looked at.
  - It ran the accounts, graphics and play groups. The one full run comes with the push after T1487.
- 2026-12-25T02:54Z blocked: Its first part is finished and green. It lands after the second outside reading, which waits for the owner's answer in T1487.
- 2026-12-25T08:34Z The reading's repairs made; unit tests pass, the image phases are being run in a VM.
- 2026-12-25T08:50Z The reading's repairs are committed on the work branch, not pushed. Unit tests and the sign-in screen's image phases pass in a local VM.
- 2026-12-25T08:51Z The repairs after the last reading are read and accepted (OS coordinator, 2026-12-25). They join the pieces' joint branch (T1521).
- 2026-12-26T11:54Z A second reading of the sign-in screen's part is in; repairing its points on a branch of the joint branch.
- 2026-12-26T13:31Z unblocked
- 2026-12-26T13:31Z The second outside reading is done. Its points are being repaired by this task's agent. Then the branch base/joint-1 gets its last full run and lands.
- 2026-12-26T13:49Z The coordinator has read the repairs of the second outside reading whole, before their commit, and accepts them. They are merged into the joint branch when the tests now queued have passed.
- 2026-12-26T14:02Z Review points repaired in the sources; unit tests pass, the image phases are being run in a local VM on a heavily loaded machine.
- 2026-12-26T14:31Z Review points repaired, committed on the work branch and not pushed. The unit tests touched and the sign-in screen's image phases pass in a local VM.
- 2026-12-26T14:34Z The review's points are repaired and joined into the joint branch (04e978219).
  - A sign-in that did not end in a shown desktop is taken back under the account's lock, and never touches a later sign-in of the same person.
  - A sign-in screen that ends eight times in five minutes gives way to the text login instead of starting for ever.
  - All its phases passed in a machine here. One check (the service ended between a session's start and its frame) failed once on a very busy machine and then passed: it is looked at again in the full run.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T16:41Z In the first joint branch. Its full run 51968231346 passed for this piece; the branch lands when the update tests, repeated after a correction of one test, are green (51975267137).
- 2026-12-26T17:36Z checked: The test image starts to a screen that takes a password, and the desktop comes
- 2026-12-26T17:36Z checked: Killed ten times, the screen is back each time; a session that crashes past its limit leads back to it
- 2026-12-26T17:36Z checked: Only rouge-greeter can open the helper's socket
- 2026-12-26T17:36Z checked: The list of accounts says who signed in last and what a sign-out could not save
- 2026-12-26T17:36Z checked: The time to the screen has a limit in the image's tests (T1136); a sign-out keeps its own
- 2026-12-26T17:36Z checked: Spec 34 section 6 says what is built; both outside harnesses have read it
- 2026-12-26T17:36Z On main. The full run shows it: the screen takes the password and the desktop comes, it is back each time it ends, and only its own user opens the helper (G20, O32). Left: one look through the lab's capture, that no console is seen between two sessions.
- 2026-12-26T19:00Z checked: No console is seen between two sessions, in the lab's capture too
- 2026-12-26T19:00Z Item 4 on the test PC, main's image: pictures of the screen about four a second, from the sign-in screen into a session and back. No console in any of them.
- 2026-12-26T19:01Z done

## Result

The sign-in screen comes at the start and between sessions, with no console in between, on the test PC too. What it does with a password is T1276's.
