---
id: T1309
title: Apps: an install does not wait for a source that it has no need of
status: done
owner: t807-apps-service
area: os
created: 2026-12-24
updated: 2026-12-24T18:08Z
parent: T516
---

## Goal

An app is installed from one source, and another source of the account does not answer. Today the install waits for it, when the app needs a runtime that is not on the computer yet: Flatpak asks every source for it.

Measured in a VM (T516): with a name server that does not answer, 60 s before the download starts, and then it works. On a network that blocks the other source, it fails after 300 s.

A person sees nothing for a minute, or an error about a source that the app has nothing to do with.

## Done when

- [x] With the other source not answering, an install whose runtime is in the app's own source begins to download within a few seconds
- [x] The other source is asked only when the app's own source does not have the runtime, and then the job says that it waits for it, and for which
- [x] A test holds both, with a name server that does not answer and with a blocked source

## Log

- 2026-12-24T08:05Z The service it changes is on main.
- 2026-12-24T08:05Z assigned: t807-apps-service
- 2026-12-24T08:08Z started
- 2026-12-24T08:08Z Started, on one branch with T1250: base/apps-own-source.
  - An app's runtime that is not here is looked for in the app's own source first; only when it is not there are the others asked.
- 2026-12-24T08:40Z Built on base/apps-own-source, not pushed yet.
  - The first half names the runtime itself when the app's own source has it, for an install and for an update that needs a new one, so no other source is asked.
  - When only another source can have it, the job says so with one new optional field in the interface: waits_for, the source's name, there with preparing at the most.
  - Each repair taken out once makes its unit test fail; 80 unit tests pass.
  - In my VM with a silent name server, and with an address that never answers, an install from our test source is done within seconds.
- 2026-12-24T08:50Z Pushed as base/apps-own-source (348d064dd): the full run 51549260689 is on its way.
  - F14 has 66 checks now, and all of them pass in my VM with a silent name server.
- 2026-12-24T08:50Z Measured in the VM, the app and its runtime from our test source: 1.2 s with a name server that does not answer, 0.7 s with an address that does not answer.
  - On the image's service before this change the first took a minute, and the second did not end within the test's limit.
- 2026-12-24T08:51Z The change is read by the coordinator and right. Two outside readings of it are under way beside its run 51549260689; it lands on both.
- 2026-12-24T09:03Z Both outside readings are in and judged against the code: nothing that loses an app or a file. Eight small points go in before the landing, with one new full run.
  - A cancelled update no longer brings the app's translation by another job; an id kept for us is refused for every piece of a plan, not only for the app that was asked for; a job says that it waits for another source only while it does.
- 2026-12-24T09:25Z Tests of the jobs that failed by chance, under load (200 repeats, four at once on two busy processors):
  - Before, as on main: 51 failures in 2,800 tests. a_setting_that_cannot_be_read_stops_updates_too failed 32 times, a_cut_job_is_said_and_its_second_half_goes_on 19 times.
  - After: none in 3,000 tests.
  - The first stopped a job that prepares before its first half was asked; two more tests had the same shape and are repaired too. The second read what the service writes down after the cleaning a moment too early.
- 2026-12-24T09:25Z The early run 51549260689 went red on another chance failure, in jobs_run_one_by_one_and_can_be_cancelled: the script that stands in for the service's program was busy, because another test started a process while it was being written.
  - Now a process of its own writes such a script. Tried apart: 36 of 8,000 could not be started the old way, none of 8,000 the new way.
- 2026-12-24T09:49Z Two more tests of the service that failed by chance, one cause for both: a program that a test starts has the test process's files and locks open for a moment.
  - Checked with threads that only start processes beside them: the lock test and what_a_cut_left_goes failed in 3 of 24 repeats. In a trial of the lock's calls alone it was held 8 times in 5,000 with such threads and never without, and the one holder that was seen was such a child.
  - The tests were wrong, not the service. Two helpers are for it now.
  - Merged with today's main (T1223, T1228). The whole suite runs 60 times under load before the push.
- 2026-12-24T10:03Z Pushed as 24dbf5196, with today's main (T1223, T1228, T916) and all nine points of the readings. Full run 51561538174; it replaces 51554846611.
  - Tests that take locks, beside threads that only start processes: 3 of 24 repeats failed before, none of 48 after.
  - The whole suite under load, 60 repeats: 59 green. The one that failed is a_refresh_that_is_killed_leaves_the_old_catalogue, of another kind: it gives a refresh 1.5 s, and on the busy processors the time ran out before the download began. Not repaired here.
- 2026-12-24T10:21Z a_refresh_that_is_killed_leaves_the_old_catalogue is repaired as well: it now kills the refresh once the test's server stands still in the first file, and not after 1.5 s.
  - Under load, 200 repeats each: 4 failures before, none after. The whole suite passes, 82 tests.
  - Held as the local commit 444aa8390, not pushed: run 51561538174 goes on. Waiting for that run.
- 2026-12-24T18:08Z checked: With the other source not answering, an install whose runtime is in the app's own source begins to download within a few seconds
- 2026-12-24T18:08Z checked: The other source is asked only when the app's own source does not have the runtime, and then the job says that it waits for it, and for which
- 2026-12-24T18:08Z checked: A test holds both, with a name server that does not answer and with a blocked source
- 2026-12-24T18:08Z done

## Result

On main. With the other source silent an install takes under a second in the image's test (0.8 s and 0.9 s, limit 15), in run 51561538174. A job that does need the other source says which one it waits for.
