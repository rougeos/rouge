---
id: T3096
title: Sign-in: Shift keeps apps closed also where people can change accounts
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:48Z
parent: T3092
---

## Goal

Who holds Shift as they sign in starts without the apps from last time. The desktop knows a sign-in by a permission file that the account service writes.

Image 44 switches on the change between accounts (T1940, T3092). Then the service writes no such file any more: it says a word, `open`, to the desktop instead. The desktop does not count that word as a sign-in, so Shift would do nothing.

Found by OS while bringing that piece up to date. It is wanted on main before image 44, or with it.

## Done when

- [x] With the service's word to open in place of the permission file, Shift held at the sign-in sets the apps aside, in a check that is red before
- [x] With the permission file it works as today
- [x] Coming to the front again, going back to one's own locked screen, and a start after a crash are no sign-in: Shift does nothing there
- [x] Everything else that asks whether this is a sign-in is looked at for the same

## Log

- 2027-01-01T19:15Z started
- 2027-01-01T19:17Z The check is written on branch kit/shift-at-sign-in (step between_people: five cases, sessions that start behind the sign-in screen) and is running before the repair, where it should fail. Cause read in the code: Shift counted as held at a sign-in only when the permission file was good at the start; the account service's word to open was not asked.
- 2027-01-01T19:26Z Before the repair, on a hosted arm64 runner: of the five cases only the word to open with Shift held failed (the apps were not set aside), the other four passed.
  - Repair pushed at c765824980: the lock says whether this is a sign-in (by the permission of the start, or because it may open the first time it comes to the front) and restoring asks it. Nothing of what opens the lock changes.
  - Now running: the whole desktop workflow on both processors (run 53187696157), and a job that breaks each condition on purpose.
- 2027-01-01T19:45Z Checked at c765824980, desktop run 53187696157, both processors, all jobs green with no failure (the two UNJUDGED lines are the portal's dialog check, which this does not touch). The five new cases, the restore cases with Shift and the new unit test pass on arm64 and x86_64.
  - Each condition broken on purpose (job gh-53187705489): counting a later coming to the front failed one case and the unit test; counting one that may not open failed three cases and the unit test; not handing the permission of the start to the lock failed four restore cases.
  - Nothing else asks whether this is a sign-in: restoring was the only reader. Nothing of what opens the lock changed. Ready for review and landing.
- 2027-01-01T19:45Z checked: With the service's word to open in place of the permission file, Shift held at the sign-in sets the apps aside, in a check that is red before
- 2027-01-01T19:45Z checked: With the permission file it works as today
- 2027-01-01T19:45Z checked: Coming to the front again, going back to one's own locked screen, and a start after a crash are no sign-in: Shift does nothing there
- 2027-01-01T19:45Z checked: Everything else that asks whether this is a sign-in is looked at for the same
- 2027-01-01T19:46Z Read by the coordinator at c765824980, every line: no condition of what opens the lock is changed. Joined into desktop 94. To be seen with the real account service on image 44
- 2027-01-01T20:22Z Desktop 94's whole desktop run is green on both processors, with the new cases of Shift (53192874973)
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
