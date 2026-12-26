---
id: T1768
title: Store — Recheck the selected app when its catalog source changes
status: done
owner: Store detail agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:11Z
parent: T1766
---

## Goal

T1766 and T1767 cover search in two windows. A person may already have the app page open when a source changes its address and keeps the same name. An older service may still supply the previous title.

Trace the selected page from the current offer to the press with the T1765 reader. Keep a current independent source usable. Use generated replies only and leave the T508 design alone.

## Done when

- [x] Compare the current selected page with a delayed offer, a same-name replacement, a disabled source and a lost refresh reply. Count every request. No automatic install, no network lookup just to search and no action on the replacement through the prior selection.
- [x] Provide a replay with both service generations. If a failure is reproduced, show the smallest correction in a private copy and record the remaining integration work.

## Log

- 2026-12-26T20:02Z started
- 2026-12-26T20:04Z Both readers retire an old Install handler correctly. A previously captured search selection still resolves the replacement under the same name, including via Reload on the open page. A new press then reached the recorder for that replacement. The older Look answer also passed through unverified title, developer and version.
  - The disabled source and late Look after a lost refresh already behaved correctly. Testing a source mark on catalog selections with both controller paths.
- 2026-12-26T20:04Z Independent replay reproduced all four baseline failures. Added returning to a stored choice after leaving its page. I kept the same app ID, branch, commit and displayed title while the source changed. Both readers allowed a new Install press for that replacement. Each recorder saw four List, one Watch, two Look and one Install request. No real installation was made.
- 2026-12-26T20:06Z A source mark added to the selection prevents a prior selection from choosing the replacement even with identical app ID, branch and commit. A fresh selection works, as does a deliberate lookup by ID. The first ten checks passed. Checking intervening work in the other window, with the normal pressure guard.
- 2026-12-26T20:10Z T1767’s combined path exposed two more cases. A selected Install reached the recorder during an explicit Refresh from the other window. It also worked after another window read a replacement ahead of Watch. A separate guard checks the shared opening before displaying or using the selected action.
  - Both cases now refuse the press. The independent verified source still permits an explicit action. All 13 new probes, 26 earlier integration cases, 166 Store tests, 22 Kit tests, strict Store types and nine controller checks passed locally.
- 2026-12-26T20:10Z checked: Compare the current selected page with a delayed offer, a same-name replacement, a disabled source and a lost refresh reply. Count every request. No automatic install, no network lookup just to search and no action on the replacement through the prior selection.
- 2026-12-26T20:10Z The two private corrections, fixture adjustments, regressions, replay commands and request traces are under build/t1768. Both generations were modeled with the T1765 decoder. All five Install requests in the 13 passing traces were deliberate positive controls. The service still cannot compare a source mark on Install after the last observation. No real operation or UI was exercised.
- 2026-12-26T20:10Z checked: Provide a replay with both service generations. If a failure is reproduced, show the smallest correction in a private copy and record the remaining integration work.
- 2026-12-26T20:11Z I replayed the combined patch with two additional return visits, one for each reader. All 15 page cases, 26 prior cases, 166 Store tests and 22 Kit tests passed along with strict types. Each return visit made one Install request only after a fresh selection and an explicit press.
  - OS T1773 asks what happens when the source changes after the last observation. Both readers need the same refresh state for an opening.
- 2026-12-26T20:11Z done

## Result

The generated comparison reproduced an old selection following a changed source. Keeping its original mark and sharing the latest observations prevented that in both readers. T1766 carries the private changes into integration. No live install was made.
