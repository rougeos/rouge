---
id: T2287
title: Checks: a change to one of our apps is judged by the jobs that read it, without the whole run
status: done
owner: t714-kept-app
area: kit
created: 2026-12-28
updated: 2026-12-28T04:13Z
---

## Goal

A change that touches only our apps waits today for a joint tree of the framework and for its whole run. Apps measured a median of 117 minutes from handing in to `main`, 83 of them waiting for a run to begin.

Since 2026-12-26, 23 of 26 commits on `main` that touch `apps/` touch nothing else that is built. Of the framework's checks only two places read our apps: the `unit` job, which runs their tests and types, and the behaviour part `files-home`.

The lead coordinator asked for a lighter way on 2026-12-27: whether a change under `apps/` alone "can safely land via a lighter/faster check or dedicated slot".

The short path is for a change that touches `apps/` and prose alone. `main`'s own whole run follows every landing and stays the judge of the whole.

## Done when

- [x] A change that touches only apps/ (and prose) starts the build and the jobs that read it, on both processor types, and a list in one place says which those are
- [x] A test fails when a check outside that list begins to read a file under apps/
- [x] Seen: a change of an app that breaks its test is red on the short path; a change that also touches kit/ gets the whole run
- [x] The measured time from the push to the verdict, short and whole, is in kit/docs/ci.md, and agents/ci.md says who may land by it

## Log

- 2026-12-28T02:37Z started
- 2026-12-28T03:10Z Short path built on kit/t2287-apps-path (e9a6df937, then 42de574c1: the Tasks app's fixture is not prose).
  - Whole run 52211878525 green: 18 min 20 s from push to verdict.
  - Short run 52212871640 (a Files app test broken on purpose): red on both types in 6 min 25 s, about 20 s of it waiting.
  - A change to kit/ and apps/ together (52213941460) got the whole run; cancelled after the plan job.
  - Hosted job 52214541929 got the built files of the branch's run through built.sh.
  - Not seen on Actions: the fallback when no run of main has built files (plan_test.py covers it).
- 2026-12-28T03:10Z checked: A change that touches only apps/ (and prose) starts the build and the jobs that read it, on both processor types, and a list in one place says which those are
- 2026-12-28T03:10Z checked: A test fails when a check outside that list begins to read a file under apps/
- 2026-12-28T03:10Z checked: Seen: a change of an app that breaks its test is red on the short path; a change that also touches kit/ gets the whole run
- 2026-12-28T03:10Z checked: The measured time from the push to the verdict, short and whole, is in kit/docs/ci.md, and agents/ci.md says who may land by it
- 2026-12-28T04:13Z done

## Result

On main (daccc5323). A branch that changes our apps alone runs the jobs that read them, on both processor types, and builds nothing. The apps' coordinator lands such a change itself after a green run it has read.
