---
id: T1493
title: Apps service: read which source an install waits for
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T19:49Z
---

## Goal

The apps service says since T1309 which other source an install waits for (`waits_for`, with the step `preparing`). Our reader does not know the field, so the unit test that holds the reader and the interface file together is red on `main`, on both processor types.

Nothing is broken for a person: a field that is not known is passed over. But every branch made from `main` has a red unit job.

It came on `main` with the rebase of the eleventh build: the run had seen the tree before the change, and no test ran after the rebase.

## Done when

- [x] A job that is preparing says which other source it waits for
- [x] The unit job is green on main on both processor types
- [x] The plain tests run after a landing's rebase, before the push

## Log

- 2026-12-24T19:11Z Kit coordinator: main's run 51645860882 read whole: this test is its only failure, on both processor types; every other job is green, macOS included.
  - The reader and its tests are on kit/t1493-waits-for (5f9659026), whose full run is 51649915651, and in the thirteenth's tree. There the kit workflow also starts at the files of the base system that our unit tests read: the services' interface files, the apps service's recorded answers, the native module's element and the desktop entries' check.
  - A script runs all plain tests in 44 seconds. From now on it runs on a landing's last tree, after its rebase.
- 2026-12-24T19:34Z Kit coordinator: the repair is on main (5f9659026). Its run 51649915651 was green on every arm64 job; main's own run 51652865609 is on its way and is read on both processor types before this closes.
- 2026-12-24T19:49Z checked: A job that is preparing says which other source it waits for
- 2026-12-24T19:49Z checked: The unit job is green on main on both processor types
- 2026-12-24T19:49Z checked: The plain tests run after a landing's rebase, before the push
- 2026-12-24T19:49Z done

## Result

On main in 5f9659026: a job that is preparing says which other source it waits for, and the unit job is green again on both processor types (run 51652865609, read on every job but the newest macOS, which decides no run).

The fault was the coordinator's: two landings went to main with this test red, because nothing was run after the rebase that brought in the OS side's change of the interface.

So the plain tests now run on the last tree of every landing, after its rebase and before the push. A change to those interface files starts the framework's run by itself from the next build on, and the OS side tells us of one before it lands.
