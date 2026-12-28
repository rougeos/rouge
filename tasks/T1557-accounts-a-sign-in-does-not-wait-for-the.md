---
id: T1557
title: Accounts: a sign-in does not wait for the resize of another person's folder
status: done
owner: t1482-agent
area: os
created: 2026-12-25
updated: 2026-12-27T03:55Z
parent: T1117
---

## Goal

Nobody waits longer than the limit at a sign-in, a sign-out or the making of an account because the service is resizing somebody else's folder at that moment.

A reading of the code on 2026-12-25 found that these requests may wait up to 30 seconds for the service's own locks, and a sign-out longer. Their limits are 5 to 7 seconds.

It has not been seen: in the tests' runs the slowest sign-in took 1.8 seconds. The case to try is a nearly full disk with one person signed in and a second one signing in.

It touches files that the joint branch changes, so it starts after that has landed (T1521).

## Done when

- [x] Measured: the slowest sign-in, sign-out and creation on a nearly full disk while another person's folder is being resized
- [x] A request somebody waits for goes before a resize that nobody waits for
- [x] A test of that case, held to the same limits as the others

## Log

- 2026-12-26T19:36Z assigned: t1482-agent
- 2026-12-26T19:36Z Given to an agent, on top of the fifth joint branch (base/joint-5), where the account service's files are settled. T1557 first: it measures the worst case before anything is changed. Then T1634 on the same branch, base/account-waits.
- 2026-12-26T19:36Z started
- 2026-12-26T19:49Z Measured on the build machine (root test, a shrink that does not end): sign-in 10.08 s, sign-out 10.06 s, creation 10.35 s against limits of 5, 5, 7 s. A real shrink with data to move took up to 6.6 s. With the change: 0.07 s, 0.10 s, 0.38 s. Running the other root tests.
- 2026-12-26T20:01Z Pushed on base/account-waits for the workflow ([image] [accounts]). Four older root tests needed a look after the change: two asserted the sharing at sign-in itself (now the pass's), one found that a full folder needs the higher threshold, one is a known device race of the build machine.
- 2026-12-26T20:07Z Read by the coordinator: accepted in its form (735c3fc50). A request no longer waits for a resize that nobody waits for.
  - Two outside readers have it now. Asked for one more step in the test: the first sign-in of an account that was made small on a nearly full disk.
- 2026-12-26T20:19Z Both outside readings are in, and it does not merge as it is: one repair round, in a simpler form.
  - A sign-in takes its first room from the reserve and hardly ever has to shrink another person's folder; the background pass fills the reserve up again seconds later.
- 2026-12-26T20:35Z Working in the review points.
- 2026-12-26T21:40Z Review points repaired, pushed (cd34a23be, runs 52012533097 and 52012533059).
- 2026-12-26T21:53Z The review points are repaired, and I read the whole change (cd34a23be). Its second and last outside readings are running.
  - A sign-in, a sign-out and a creation take back from others only what is truly missing; the sharing is the pass's. For the seconds until that pass a person who signs in beside another has the smallest free room.
  - Accepted: a shrink that is ended loses the piece it was moving, so requests that come faster than about one a second would hold it. Only root's programs and the sign-in screen can ask.
- 2026-12-26T22:08Z Review points repaired. Root and unit checks on the build machine under way; the push waits for the image run in progress to end.
- 2026-12-26T22:24Z Review points repaired and pushed (293c6782f); root and unit checks pass on the build machine; the image run and the root-test run are in progress.
- 2026-12-26T22:26Z The last repair round is read and accepted. New in it: the sharing of space runs right after a sign-in and not at the next tick, so that a person who copies much at once finds the room. An image run is under way; it lands after the seventh joint branch.
- 2026-12-26T23:21Z A new account now sets aside only the smallest folder; flush tests given a lower ceiling. Pushed; image and root-test runs in progress.
- 2026-12-26T23:27Z The refused eighth account: the rule was at fault. A new account now sets aside only the smallest folder and gets its share at the first sign-in. The coordinator read the change: right, and less code than before. The full runs are under way.
- 2026-12-27T00:02Z Review points repaired, at 759c72d68. Root-test run 52024074381 passes. Image run 52024074436: every accounts group passes but SV11, a known failure repaired on main since. Waiting for the coordinator to read and land.
- 2026-12-27T00:26Z Accepted, and in the eighth joint branch (local). The image run 52024074436 passed every test but SV11, whose repair is on `main` since.
  - Two unit tests of the account service no longer depend on how busy the machine is: 100 repeats, none failed.
- 2026-12-27T01:20Z In the eighth joint branch; its full run has started (52037241345).
- 2026-12-27T03:05Z blocked: the eighth joint branch on main: its second full run is under way
- 2026-12-27T03:55Z unblocked
- 2026-12-27T03:55Z checked: Measured: the slowest sign-in, sign-out and creation on a nearly full disk while another person's folder is being resized
- 2026-12-27T03:55Z checked: A request somebody waits for goes before a resize that nobody waits for
- 2026-12-27T03:55Z checked: A test of that case, held to the same limits as the others
- 2026-12-27T03:55Z done

## Result

On main with the eighth joint branch. On a nearly full disk, with another person's folder being resized, the resize stops for whoever waits: the image test (GB9) holds a sign-in, a sign-out and a creation to the same limits as the others.
