---
id: T325
title: Delivery: published builds carry a version (D194)
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:18Z
---

## Goal

A published build has a version, in the owner's scheme (D194): 1.<UTC date as YYYYMMDD>.<N>, N the build workflow's run number.

It is carried by the image's version label (what the updater shows for the running and the staged image), by a registry tag beside the tag per commit, and by the Release's title (as YYYY-MM-DD.N) and notes. It is not written into the image's files, so that two builds of one commit stay identical.

The label has to be set where the image gets its final form (the sealing step), so that the lab's name and the dev name still share one digest.

The rollback rules (T265) order versions by it: date, then N, as integers, and anything that does not match the format is refused.

## Done when

- [ ] bootc status on an installed machine shows the version of the running and of the staged image, for both architectures The registry holds a tag with the version for each published build, and the Release's title and notes show it Two builds of one commit still give the same composefs digest: the version is in no file of the image A helper that parses and orders versions, with its self-test, for T265 to use
