---
id: T325
title: Delivery: published builds carry a version (D194)
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T11:33Z
---

## Goal

A published build has a version, in the owner's scheme (D194): 1.<UTC date as YYYYMMDD>.<N>, taken from the commit that was built (the owner's answer below): the date is the commit's committer date in UTC, N the number of commits reachable from it.

It is carried by the image's version label (what the updater shows for the running and the staged image), by a registry tag beside the tag per commit, and by the Release's title (as YYYY-MM-DD.N) and notes. It is not written into the image's files, so that two builds of one commit stay identical.

The label has to be set where the image gets its final form (the sealing step), so that the lab's name and the dev name still share one digest.

The rollback rules (T265) order versions by it: date, then N, as integers, and anything that does not match the format is refused.

## Choice

What the version's last two parts are taken from. You said to re-use the reference app's scheme (D194: 1.<UTC date>.<N>), then, to the desktop's coordinator, that image and framework versions need not be aligned, 'unless we want them to be aligned? In which case we should use the commit or something.' (its relay; I did not read it myself).

Two ways, same format:

(1) From the commit. The date is the commit's, N is the number of commits on main up to it (today's head would be 1.20261221.1633).
Any workflow computes the same version from the same commit, so the image and the framework agree when built from one commit, with nothing to coordinate.
Two builds of one commit get the same version, so it can also be written inside the image's files without breaking identical builds.
It differs from the reference app in what N counts. A commit published on two channels has one number on both. The image carries the framework at a pinned commit, usually older, so its metadata names both either way.

(2) From the build run, as the reference app does. The date is the run's, N is the build workflow's run number.
One rising sequence across channels, exactly the scheme you named.
A rebuild of the same commit gets a new version, and the version cannot be inside the image's files (every build would differ), only in its label and tags. The framework, released by itself, has its own numbers.

1. From the commit
2. From the build run, as the reference app

Lean: 1

## Answer

- 2026-12-21T11:32Z option 1: From the commit

## Done when

- [ ] bootc status on an installed machine shows the version of the running and of the staged image, for both architectures
- [ ] The registry holds a tag with the version for each published build, and the Release's title and notes show it
- [ ] Two builds of one commit still give the same composefs digest: the version is in no file of the image
- [ ] A helper that parses and orders versions, with its self-test, for T265 to use

## Log

- 2026-12-21T10:18Z Coordinator: on what the third part counts, the owner's words as relayed by the desktop's coordinator (said to it, not read by me): 'Ok but then we have a workflow that assembles everything no? It's okay if the kit and image versions are not aligned.' That agrees with D194 as applied: N is the run number of the build workflow that assembles the image, whatever framework commit it pins; the framework, where it is released by itself, has versions of its own
- 2026-12-21T10:18Z asked: What the version's last two parts are taken from. You said to re-use the reference app's scheme (D194: 1.<UTC date>.<N>), then, to the desktop's coordinator, that image and framework versions need not be aligned, 'unless we want them to be aligned? In which case we should use the commit or something.' (its relay; I did not read it myself). Two ways, same format: (1) From the commit. The date is the commit's, N is the number of commits on main up to it (today's head would be 1.20261221.1633). Any workflow computes the same version from the same commit, so the image and the framework agree when built from one commit, with nothing to coordinate. Two builds of one commit get the same version, so it can also be written inside the image's files without breaking identical builds. It differs from the reference app in what N counts. A commit published on two channels has one number on both. The image carries the framework at a pinned commit, usually older, so its metadata names both either way. (2) From the build run, as the reference app does. The date is the run's, N is the build workflow's run number. One rising sequence across channels, exactly the scheme you named. A rebuild of the same commit gets a new version, and the version cannot be inside the image's files (every build would differ), only in its label and tags. The framework, released by itself, has its own numbers. (1: From the commit; 2: From the build run, as the reference app)
- 2026-12-21T11:32Z answered: option 1 (From the commit)
- 2026-12-21T11:32Z started
- 2026-12-21T11:33Z Coordinator: the owner's answer read here: 'From the commit'. Recorded in D194, spec 25 and the tracker. N is the count of every commit reachable from the built commit (git rev-list --count), my choice over the count along main's own line: it rises with every new head by construction, even if a merge is once made the wrong way round. Today's head by it: 1.20261221.2124. The version stays out of the image's files for now, for the cost of a file that changes at every commit, no longer for reproducibility. Queued behind T262
