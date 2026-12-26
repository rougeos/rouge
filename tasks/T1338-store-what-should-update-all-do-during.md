---
id: T1338
title: Store — What should Update All do during an automatic update?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T12:34Z
parent: T508
---

## Goal

The system can keep an automatic update in the background or, after an explicit request, treat it as the person’s job. Asking again adopts the existing work. It does not download a second copy. T1332 exercised both paths with generated replies.

## Choice

When apps are already updating automatically, should the Store just show progress, or offer an Update Now button?

I suggest showing progress. Update Now would give the existing job priority as a manual request and let the person cancel the group. It would not start a second download.

1. Show progress while the automatic update runs.
2. Offer Update Now to take over the existing update.

## Answer

- 2026-12-26T11:48Z wrote: Auto updating will follow some rules to only trigger when the user is either not using the machine, or not using the apps being updated. Update now is needed to let the user update anyway, with a confirmation dialog in case some apps will need to be closed.

## Done when

- [ ] Record how to present a running automatic update and whether the person may explicitly take it over. Apply the answer to the Store action and the next design review.

## Log

- 2026-12-24T08:20Z started
- 2026-12-24T08:20Z asked: When apps are already updating automatically, should the Store just show progress, or offer an Update Now button? I suggest showing progress. Update Now would give the existing job priority as a manual request and let the person cancel the group. It would not start a second download. (1: Show progress while the automatic update runs.; 2: Offer Update Now to take over the existing update.)
- 2026-12-26T11:48Z answered: Auto updating will follow some rules to only trigger when the user is either not using the machine, or not using the apps being updated. Update now is needed to let the user update anyway, with a confirmation dialog in case some apps will need to be closed.
- 2026-12-26T12:34Z D540 requires Update Now while automatic updates would wait. Identify and confirm any apps that must close. Staging a version for the next start need not interrupt anyone. Asked OS how to handle a job already running.
