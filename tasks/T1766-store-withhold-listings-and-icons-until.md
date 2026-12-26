---
id: T1766
title: Store — Withhold listings and icons until their source is confirmed
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:45Z
parent: T1727
---

## Goal

T1761 saw the old catalog under the replacement address, including its title and both icon sizes. OS T1765 will record the source that supplied the catalog. Kit will return an unknown origin for older replies.

Use that answer before reading a folder or publishing a saved result. Preserve a second verified source while the first is unresolved. Exercise both Store readers in a private copy of T1760 with generated data while the service and Kit changes are in progress.

## Done when

- [ ] Reproduce a fresh import with a new source mark and the prior catalog before the first refresh. Cover missing and mismatched origin, a failed refresh and a successful refresh with identical catalog bytes. Keep lookups, text, icons and saved selections tied to the right source.
- [ ] Check reconnection, another window and a delayed prior read. Count local and network calls. Make the private patch and replay available for review, distinguishing the proposed Kit answer from its eventual implementation.

## Log

- 2026-12-26T19:38Z started
- 2026-12-26T19:40Z T1760 can mint a new saved key from a replacement source and its previous catalog. The folder reader also schedules the read. Checking both entry points and the listing resolver with generated replies under the proposed Kit type.
- 2026-12-26T19:42Z Both readers offered the wrong row on a fresh List. The saved reader also accepted an exact key from an earlier valid catalog. A selection during Watch delivery succeeded only in the direct reader. Testing its use of the same observation as saved search.
- 2026-12-26T19:43Z With the proposed field, all seven unknown or mismatched cases yielded no import key or listing. Two independent readers shared one Watch. Recovery needed a confirmed List after successful Refresh even with identical bytes. All 162 existing Store tests and five generated checks passed. Replaying against the new OS branch’s actual Kit reader next.
- 2026-12-26T19:43Z Coordinator replayed the two readers and the saved index with the proposed field. All 162 Store cases and five source checks passed. Added the observed 922 ms lag to an independent reconnect check. Two readers made six local List calls in total, with no lookup or refresh. Neither accepted a retired selection. Sixteen repeats of the current mark caused no further reads.
  - OS clarified that the daily update check does not fetch a catalog. T1767 covers a single shared attempt to recover an unverified catalog.
- 2026-12-26T19:45Z Replayed with the actual Kit decoder at ea024debf. The prior code failed all nine probes, including the installed trial’s reconnect order. The proposed change passed those nine, 164 Store tests, 22 Kit tests, strict types and eight controller checks. Each of seven unverified catalog cases yielded zero listings and no import key.
  - An older service can still supply an unverified title in the raw offer. Neither reader used it. Keep direct display of that field out of the Store page until its source is verified. This was a local controller check with generated answers.
