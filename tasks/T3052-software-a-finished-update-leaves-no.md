---
id: T3052
title: Software: a finished update leaves no line about an unknown job
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:56Z
parent: T851
---

## Goal

Update All was pressed while the automatic update was at work. The app was updated, and the line “Job accepted. Its current status is unavailable.” stayed on Updates. Seen once, with image 39 on arm64, 2027-01-01.

The words are also those of a program. A person wants to know whether the app is updated.

## Done when

- [x] The case is made in a test: a press that joins a job already at work, which then ends
- [x] Once the app is up to date the line is gone; where the result is truly not known, it says so in plain words, with what to do

## Log

- 2027-01-01T12:17Z started: For desktop 92. The agent that found it repairs it.
- 2027-01-01T12:20Z Cause: Update All pressed during the automatic update is given the service's own group, which stays the service's, so Software saw no job of its own and said its status was unavailable. The group is now told of (not cancellable); a result not seen says to reload and check, and nothing once all is up to date. Tests failed before. Pushed on kit/t3051-after-remove; hosted run started.
- 2027-01-01T12:20Z checked: The case is made in a test: a press that joins a job already at work, which then ends
- 2027-01-01T12:20Z checked: Once the app is up to date the line is gone; where the result is truly not known, it says so in plain words, with what to do
- 2027-01-01T12:34Z Desktop 92 is merged into kit/t3051-after-remove (ed085c262a): 332 Software tests and types pass. A trial merge onto the joined page (kit/t3034-t3039-join, 666000423b) has no conflict, and there 349 tests and types pass. The hosted run on both processors was started again.
- 2027-01-01T14:07Z Kit has read it and joined it into desktop 92 (kit/joint-92, fbb27e418f).
- 2027-01-01T14:39Z Confirmed on x86_64 too, on the joined head (53148838178).
- 2027-01-01T15:07Z done
- 2027-01-01T18:56Z Image 42, x86_64 hosted (run 53181695451): an app taken back one commit, Update All: 'No updates available.' and 'Recently Updated', no line about a job. A plain update, not one joined while already at work.
- 2027-01-01T18:56Z Image 42, x86_64 hosted (run 53181695451): an app taken back one commit, Update All: 'No updates available.' and 'Recently Updated', no line about a job. A plain update, not one joined while already at work.

## Result

A finished update in Software leaves no line about an unknown job. On main with desktop 92 (466f14c760).
