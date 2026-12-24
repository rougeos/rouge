---
id: T1347
title: Build tools: one sealed test disk for each image, and unit files checked in the lint job
status: in-progress
owner: t1347-waits
area: os
created: 2026-12-24
updated: 2026-12-24T08:50Z
parent: T1342
---

## Goal

Two waits that slow every agent down, cut in the build tools. From tonight's measurements (T1342).

- On the Mac each agent seals a test disk of its own from the same image. At 08:36Z on 2026-12-24 three were at it: the Mac was 98 % busy and its disk moved 400 MB/s. A disk for one image made once and cloned for each user costs one sealing.
- A service unit that breaks one of our rules is found by the step after the image build, 43 minutes into the run. What can be read from the unit files in the repository can be said by the lint job, in the first minutes.

## Done when

- [ ] A second machine from the same image starts from a clone of the first one's sealed disk, with its own key and its own state, and the times before and after are written down
- [ ] A unit file in the repository that breaks a rule fails the lint job, with the file's name, in under five minutes; the check after the build stays
- [ ] Neither check nor tool lets something through that is refused today, with a planted fault for each

## Log

- 2026-12-24T08:50Z assigned: t1347-waits
- 2026-12-24T08:50Z started
