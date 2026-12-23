---
id: T714
title: An app that crashes at its start: the launch is answered at once
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T11:25Z
---

## Goal

An app that crashes while it starts leaves whoever launched it waiting for two minutes: the session bus does not learn that the start failed, and holds the call for its whole 120 s. To a person, a press on the app's icon does nothing.

Measured by the base system on the lab machine, 2026-12-23: the same for an error at once, a crash after 0.3 s and a missing program.

A way that works, tried there: when the app's unit fails, a small helper takes the app's name on the bus for a moment and ends. The bus then answers everyone who waits, 47 to 59 ms after an error at once and about 100 ms after a crash.

## Done when

- [ ] An app that dies before it owns its name: the caller has an error within a second, on the image, and the launcher can say which app did not start
- [ ] A kept app that crashes again and again still comes back by itself, and a press during that time starts it at once
- [ ] The helper never holds the name when the app starts again, shown by a check with the two racing

## Log

- 2026-12-23T10:15Z started
- 2026-12-23T10:16Z Design sent to the coordinator, before code.
  - Read in our own start: an app has its name before any of its code runs. So a start that dies before that (Node, the native module, the declaration, the bundle's file) is the two-minute wait; an app whose code fails while loading has already answered yes, and nothing opens. The second needs its own change: the first launch answered once the app's code has loaded.
  - Proposed for the first: ExecStopPost= in the app's own unit instead of OnFailure= and a template unit. The manager starts the unit again only once it has ended, so the helper cannot race with the app, and there is no second unit to start. To be tried on a machine with a user manager.
  - The helper answers the held calls with an error of its own, com.rougeos.Launch.DidNotStart, naming the app.
- 2026-12-23T10:18Z OS coordinator: the trial again with ExecStopPost= in the app's own unit, on the lab PC (dev image c972fac7a, dbus-daemon, systemd 261), throwaway services, Type=dbus, a helper that takes the name and leaves.
  - It runs at every end and the waiting caller is answered: 44 ms for an error at once, 406 ms for a crash after 0.3 s, 43 ms for a missing program, 360 ms for a unit with Restart=on-failure and at each of its failures
  - A program that ends with 0 and never owned its name: SERVICE_RESULT is 'success', and the unit is inactive, not failed. Its caller is held just the same, and is answered in 49 ms. So the helper cannot decide by SERVICE_RESULT whether someone waits
  - It also runs after an ordinary stop (success, killed, TERM)
  - A start asked for while the helper runs is NOT run afterwards: a second call on the bus joins the first and gets its answer, and systemctl start ends with the old failure. A call after it is over starts the app as usual. So the helper must be short
- 2026-12-23T10:20Z The OS coordinator's trial holds for ExecStopPost=. One rule changed from it: the helper does not ask for the name after every stop.
  - After an ordinary close the bus may hold a launch for the start queued behind the stop (T579); a helper that took the name then would answer it 'did not start'.
  - So: nothing at an exit with 0, and otherwise the manager's times say whether this start ever had its name. Only one that never had it is answered for.
  - Writing step 1.
- 2026-12-23T10:24Z Step 1 is written on kit/t714-did-not-start (on T693's head), not compiled yet:
  - the app's unit runs kit-react did-not-start each time it stops (ExecStopPost=);
  - it answers what the bus holds with com.rougeos.Launch.DidNotStart and the app's id, only for a run that never had its name;
  - a start from a terminal reads the unit's times and says at once that the app did not start.
  - A check with a stand-in for the user manager (launches, not-started), and a job that also takes out each of the two rules. It goes on the build machine when T630's job has ended.
  - Now step 2: the first launch answered once the app's code has loaded.
- 2026-12-23T10:27Z Step 2 is written (cd2eef28b), not compiled yet: a launch that had the app started is answered once the app's code has loaded, with DidNotStart if it fails to, as taken after 10 s; if the process dies the bus ends the call.
  - The checks are launches not-started and loading. The job also measures how long a first launch waits, with and without this, for a small app and for Files.
- 2026-12-23T11:13Z Both steps pass on the build machine at 0de05d0ae: the cli's 54 tests, kit-core's 31 of launch, the whole launches part 124 PASS, 0 FAIL, 4 UNJUDGED (the container makes no other root).
  - The unit's program takes 17 ms, Node included. A failed load is told to its callers 1 ms after it.
  - With three of the rules taken out, 8 of the 9 new checks fail; the ninth is about none of them.
  - The time a first launch waits, before and after, was not measured: the session had been stopped before it, a fault of the job's script. It runs again as a job of its own.
- 2026-12-23T11:13Z The build machine refused the measurement: 14 GB free, 15 needed. Asked again every 15 minutes, for two hours.
- 2026-12-23T11:24Z The build machine has room again: the measurement is submitted (20261223-112410-ce31), at 100ce3683.
- 2026-12-23T11:25Z How long a first launch waits, on the build machine (12 rounds each, medians), answered at once and once the app's code has loaded:
  - the first frame: Files 65 and 64 ms, a small app 34 and 34 ms: the window comes as soon as before;
  - the call's answer: Files 22 and 55 ms, the small app 22 and 46 ms.
  - 'At once' is the same build with the wait's bound at 0. Sent to the coordinator, with the head 100ce3683 for its reading.
