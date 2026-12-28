---
id: T1766
title: Store — Withhold listings and icons until their source is confirmed
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-27T04:45Z
parent: T1727
---

## Goal

T1761 saw the old catalog under the replacement address, including its title and both icon sizes. OS T1765 will record the source that supplied the catalog. Kit will return an unknown origin for older replies.

Use that answer before reading a folder or publishing a saved result. Preserve a second verified source while the first is unresolved. Exercise both Store readers in a private copy of T1760 with generated data while the service and Kit changes are in progress.

## Done when

- [x] Reproduce a fresh import with a new source mark and the prior catalog before the first refresh. Cover missing and mismatched origin, a failed refresh and a successful refresh with identical catalog bytes. Keep lookups, text, icons and saved selections tied to the right source.
- [x] Check reconnection, another window and a delayed prior read. Count local and network calls. Make the private patch and replay available for review, distinguishing the proposed Kit answer from its eventual implementation.

## Log

- 2026-12-26T19:38Z started
- 2026-12-26T19:40Z T1760 can mint a new saved key from a replacement source and its previous catalog. The folder reader also schedules the read. Checking both entry points and the listing resolver with generated replies under the proposed Kit type.
- 2026-12-26T19:42Z Both readers offered the wrong row on a fresh List. The saved reader also accepted an exact key from an earlier valid catalog. A selection during Watch delivery succeeded only in the direct reader. Testing its use of the same observation as saved search.
- 2026-12-26T19:43Z With the proposed field, all seven unknown or mismatched cases yielded no import key or listing. Two independent readers shared one Watch. Recovery needed a confirmed List after successful Refresh even with identical bytes. All 162 existing Store tests and five generated checks passed. Replaying against the new OS branch’s actual Kit reader next.
- 2026-12-26T19:43Z Coordinator replayed the two readers and the saved index with the proposed field. All 162 Store cases and five source checks passed. Added the observed 922 ms lag to an independent reconnect check. Two readers made six local List calls in total, with no lookup or refresh. Neither accepted a retired selection. Sixteen repeats of the current mark caused no further reads.
  - OS clarified that the daily update check does not fetch a catalog. T1767 covers a single shared attempt to recover an unverified catalog.
- 2026-12-26T19:45Z Replayed with the actual Kit decoder at ea024debf. The prior code failed all nine probes, including the installed trial’s reconnect order. The proposed change passed those nine, 164 Store tests, 22 Kit tests, strict types and eight controller checks. Each of seven unverified catalog cases yielded zero listings and no import key.
  - An older service can still supply an unverified title in the raw offer. Neither reader used it. Keep direct display of that field out of the Store page until its source is verified. This was a local controller check with generated answers.
- 2026-12-26T19:45Z OS T1765 at ea024debf supplied the actual Kit reader during the trial. It passed 22 reader checks. The Store passed 164, strict types and eight controller checks. Both readers rejected the retained press during Watch delivery. A fresh import opened just the independent source. Reopening did not expose the saved key until List confirmed the source again.
- 2026-12-26T19:45Z checked: Reproduce a fresh import with a new source mark and the prior catalog before the first refresh. Cover missing and mismatched origin, a failed refresh and a successful refresh with identical catalog bytes. Keep lookups, text, icons and saved selections tied to the right source.
- 2026-12-26T19:45Z All nine generated controls failed before the change and passed with both the proposed field and T1765 reader. The two windows shared one Watch and opened a second only after disconnect. Late folder, List, Look, publication and icon replies did not bring back the retired entry. Calls to Look and Refresh required explicit actions.
  - An older service can still put an unverified title in a raw Look answer. The catalog readers withheld its row and icons. A future page must avoid trusting that raw label. Patches, call counts and offline replay are under build/t1766. No installed service was exercised.
- 2026-12-26T19:45Z checked: Check reconnection, another window and a delayed prior read. Count local and network calls. Make the private patch and replay available for review, distinguishing the proposed Kit answer from its eventual implementation.
- 2026-12-26T19:46Z Final check with the new cold import case and the additional reconnect case. All ten reproduced a failure without the patch and passed with it. Both readers withheld a folder whose supplier changed before publication. The 164 Store and 22 Kit tests passed again.
- 2026-12-26T19:46Z blocked: Ready for integration once OS T1765 and the T1760 Store changes land. Check the version on main and both Linux architectures before landing. Verify the installed service separately.
- 2026-12-26T19:55Z Include the T1767 shared refresh when integrating both readers. Check a failed refresh, a change of address and a fresh login with an older catalog on the installed service. Its daily update check does not fetch a catalog.
  - In the separate T1767 experiment, a verified source stayed visible during a local confirmation only when an unchanged refresh of a hidden source and matching Watch and List marks allowed it.
- 2026-12-26T20:11Z Carry the source mark with catalog selections on the open page and on return visits (T1768). The two windows have to share refresh state. Either window can read a replacement before Watch reports it. Suppress unverified labels on older offers and recheck both paths with the installed service.
  - T1773 asks OS what Install guarantees for a change after the last observation.
- 2026-12-26T20:19Z T1773 confirms Install checks the reviewed build. Later updates follow the source name.
  - Keep the mark across the job, compare it with a fresh List after Done and track further changes. If it differs, say that the source changed. The mark covers more than its address.
  - Keep or remove requires a person’s choice. OS T1600 covers pausing updates pending review.
- 2026-12-26T20:36Z T1777 kept the reviewed source through a completed Install and later changes during one Store session. Integrate that comparison after the T1768 selection check.
  - It relies on the actual Kit source marks and does not identify a replacement installed before the first reading.
- 2026-12-26T21:18Z blocked: The search reader landed in 29a9b5617. Waiting for OS T1765 to publish catalog origins on main. Include the two-window corrections from T1793 before integration. Both Linux architectures and a separate installed check remain.
- 2026-12-26T21:22Z T1793 reproduced a stale listing in both readers on main. Include its shared comparison across search windows at integration. A late reply cannot prove which source was current. Withhold disputed results until another local reading agrees and keep the in-flight refresh attempt through the next List.
  - In my private replay all 234 checks passed. T1798 checks the page and receipt separately. OS T1765 is still required.
- 2026-12-26T21:28Z Use the T1798 check alongside T1793. A disputed source could disappear from Search while its open page still allowed Install. After correction both readers withheld the action and the source confirmation without erasing the result. Share the same refresh controller across every window.
  - The generated integration passed 277 tests with the proposed reader. At 21:28 UTC, 105 minutes after OS confirmed the interface, T1765 still awaited integration. Asked OS once for the current revision and timing.
- 2026-12-26T21:29Z OS confirmed that ea024debf passed its own image test and the reader is unchanged. The fifth joint run began at 21:26 UTC. If successful, T1765 and T1722 follow. Use the announced main revision for the integration and recheck both readers with an older catalog on the installed service.
- 2026-12-26T21:29Z blocked: OS will announce T1765 on main after the fifth joint run. Then integrate the catalog checks, a shared refresh, and the T1793 and T1798 corrections. Both Linux targets and a separate installed check remain.
- 2026-12-26T21:39Z The private patch from T1799 (a127c31486a3) applies in one step over the ea024debf reader and 12c334088 update correction. I reran 177 Store and 22 Kit checks and verified the four failure cases.
  - Use the same refresh controller in every window. Confirm with two readers after both dependencies land. Checks of observed changes cannot rule out a replacement the service has yet to report.
- 2026-12-26T22:06Z T1789 landed in d03b844eb and matches the correction used by T1799. The source reader in OS T1765 remains on its work branch.
- 2026-12-26T22:40Z OS confirmed the seventh build includes T1765. On 044cf6c97 the Store matches Kit 33 and the actual source mark decoder is present. T1819 can prepare the local change now. Wait for T1765 on main before combining with Kit and checking both Linux targets.
- 2026-12-26T22:45Z The combined T1819 change now has a signed local commit d223e9213. The actual reader on 044cf6c97 passed all 177 Store tests and 22 Kit service tests in my replay. Kit has the request for joint verification after T1765 lands.
- 2026-12-27T00:24Z OS T1765 landed in 29d4c7774. A catalog from an older service has no supplier mark until refresh succeeds. T1819 is ready for Kit to combine. Asked OS for an image to repeat the installed comparison with the new reader.
- 2026-12-27T00:24Z blocked: Waiting on Kit T1819 for both Linux targets and a separate comparison with the installed service.
- 2026-12-27T00:36Z The two-window comparison at 278296ed9 matched d223e9213. On a mismatched source, neither direct nor saved search offered the original entry. After a verified refresh with identical bytes, saved search still waited for the new source key. OS has the caller for the installed image check in T1869.
- 2026-12-27T01:35Z T1819 landed on main at bdbc2b254. The tested Store tree matched the reviewed change and passed all 177 tests on both Linux architectures. OS T1894 includes the F14 check with the Store reader.
- 2026-12-27T01:35Z blocked: Waiting for the installed catalog comparison in OS T1894 and Apps T1869.
- 2026-12-27T04:45Z unblocked: I compared the five installed readings in F14 with the offline cases in T1869. All five matched.
- 2026-12-27T04:45Z done

## Result

The change landed in a707523a2. The Store withholds unconfirmed results and keeps a verified second catalog available. Both Linux targets passed all 177 Store tests. T1869 confirmed the five source decisions with the installed service. The two-window and saved search cases used generated replies.
