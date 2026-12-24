---
id: T1223
title: Sign-out: the compositor is told before the first program is ended
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T09:25Z
parent: T426
---

## Goal

The compositor is told before the first program of a person is ended at a sign-out, so that it can note which apps and windows are open and take their last pictures (T426, D242).

At a restart or a shutdown the login service gives that word already. At a sign-out nobody does: all programs are ended at once.

## Done when

- [ ] Before its first signal the account service starts one unit of the base as that person, which calls the compositor's socket and has 1 second; the sign-out goes on whatever comes
- [ ] A compositor that hangs, is missing or answers nonsense costs that second and no more; the sign-out's limit of 5 seconds holds
- [ ] An image test shows the order at a sign-out, at systemctl reboot, and at the end of the session alone

## Log

- 2026-12-24T04:26Z Settled with the agent of T426: the socket is $XDG_RUNTIME_DIR/rouge-compositor/session, the call com.rougeos.Session.Ending() with an empty reply. The compositor makes the socket, for the person alone, and answers when its record and pictures are written.
  - At a restart the compositor holds a delay line of its own at the login service. The image test also shows that it may take that line from the person's service manager, outside the login session: nobody has tried that yet.
  - It starts once the kit coordinator has accepted T426's page.
- 2026-12-24T04:42Z started
- 2026-12-24T04:42Z Started on base/signout-word. Design: a system template unit run as the person calls the socket with varlinkctl; the service waits at most 1 s for it.
- 2026-12-24T04:50Z Written: the look, the call's unit, unit test, image test LV3 and its stand-in; specs 26 and 34 say it. Account tests: the new one passes; 39 others fail on the build machine, the same as on main.
- 2026-12-24T05:01Z Committed (not pushed). On an aarch64 VM with the branch's parts laid over a TEST image, LV3 passes; the login service accepts the delay line from the person's manager. Waiting for the coordinator's reading.
- 2026-12-24T05:03Z Read by the coordinator and accepted, one point: the test also holds the answered case to a second in all. In a VM the word costs a sign-out about a tenth of a second when it is answered, and one second when the compositor is silent.
  - Both outside readings of the account service's part are under way.
  - It lands after T617, which changes the same function.
- 2026-12-24T05:10Z The first outside reading is in. Four small points went to the agent. The one to try: whether the word's unit can be started while the computer shuts down.
- 2026-12-24T05:13Z The two outside readings' points are in and committed; LV3 passes again on the VM. Not pushed: waits for T617 and T882.
- 2026-12-24T05:14Z Both outside readings are answered, and the coordinator read and accepted the last commit.
  - Seen at a real restart: the person's session and its folder are gone before the account service stops, so there the word comes from the login service alone, and the unit became simpler.
  - A compositor that does not answer is given up after 0.8 s, before the first program is told to end.
  - It waits for T617 and T882 on main, then one push and one full run.
- 2026-12-24T07:48Z Merged main and pushed base/signout-word for one full run.
- 2026-12-24T08:36Z Merged main (order unchanged: the compositor is told before the first program is ended); one push for a new full run.
- 2026-12-24T09:25Z Run 51547074792: x86_64 green. The arm64 image job failed on a chance test of the apps service; its failed jobs started again, once.
