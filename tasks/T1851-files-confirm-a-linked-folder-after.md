---
id: T1851
title: Files — Confirm a linked folder after overlapping refreshes
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:50Z
parent: T943
---

## Goal

T1846 checked a link when it became visible. Open and Save check it a second time when the person confirms the folder. Exercise that second lookup during two refreshes, from a single visibility report through the final document choice. Use the combined source at feeeddc2d and generated folders.

Keep this a private controller check. No preview or visual tests, launches, portal requests or writes to a real folder.

## Done when

- [ ] Check an unchanged listing and a destination change while the activation lookup is pending, for Open and Save. Follow the result to the chosen file or proposed Save target and preserve the typed name. Check a canceled attempt and an old callback after selection changes.
- [ ] Distinguish the two lookups, count confirmations and compare with a weakened or earlier copy. Provide a bounded replay and explain what the fake resolver and controller cannot establish about an installed window.

## Log

- 2026-12-26T23:50Z started
- 2026-12-26T23:50Z The activation lookup calls the same cache method as the visible lookup, but with a separate cancellation signal tied to the current request.
  - I will report one visible range, then start one refresh at activation and hold another after the source stamp returns. A generated intermediate link allows the destination to change without changing the source listing.
