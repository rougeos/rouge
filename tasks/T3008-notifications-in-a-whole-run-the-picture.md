---
id: T3008
title: Notifications: in a whole run, the picture beside a banner differed twice, and nobody knows why
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:17Z
parent: T1832
---

## Goal

The check notices.stacked-accents-cover-nothing-beside-them compares a banner with plain words and one with accents stacked on a letter. On 2027-01-01 it was red twice on arm64, in two whole runs (53094334398 and 53095911918), with nearly the same figures. Each was green when it ran again.

The two pictures differed over the whole banner, and also 8 points above it and some below, where nothing of a banner is drawn. So a banner that comes late does not explain it. It may be a fault of drawing that people could see.

38 repeats of that part on four machines were green. The pictures of the red runs were not kept. From the small build after the 89th on, a red check keeps both in the run's logs (kit-logs-behaviour-3, notices-accents-plain.png and -stacked.png).

## Done when

- [ ] The two pictures of a red check are looked at, and it is said whether the desktop or the check is at fault
- [ ] It is repaired, with a check that was red for it
