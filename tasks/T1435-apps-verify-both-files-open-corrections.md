---
id: T1435
title: Apps — Verify both Files Open corrections with the current framework
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T13:21Z
parent: T118
---

## Goal

T1427 and T1432 stop a command using a listing the cache already invalidated. T1434 checks a save after dispatch. Keep the correction for the visible browser and the document controller together.

## Done when

- [x] Check the two reviewed patches with the current framework. Compare the earlier failure, the working command controls and all grouped document cases. Include a relevant correction from review only if warranted.
- [x] Run one combined build on top of the accepted Files revision, inspect the two Linux targets and check what reached main. Keep pending design and selection policy separate.

## Log

- 2026-12-24T12:11Z started
- 2026-12-24T12:11Z 20a7de653 and 407d7c262 apply to 9c03aea91 without altering its Kit files. The arm64 check passed 855 cases with two expected skips, including the folder and group regressions. The original folder test and four group cases failed without the changes. Review T1434 before the shared build.
- 2026-12-24T12:12Z checked: Check the two reviewed patches with the current framework. Compare the earlier failure, the working command controls and all grouped document cases. Include a relevant correction from review only if warranted.
- 2026-12-24T12:12Z blocked: The six reviewed paths are staged and match the 855-test arm64 pass. Waiting for the accepted revision in T1426 before a combined push.
- 2026-12-24T12:28Z Adding the optional thumbnail reader and its write bound from T1437 and T1439 to the two Open changes. Ten Files paths now staged against 9c03aea91. The combined Files sources match fe7f6d037, keeping the newer README from main. T1442 covers cancellation.
- 2026-12-24T12:29Z The interim 974029e6d tree passed 862 Linux arm64 checks and skipped two absent-helper cases. All 849 prior cases and 13 additions appeared exactly once apart from any repeated names already in the previous suite. The staged tree matched. T1442 reproduced two blocked reads on this revision’s thumbnail path.
- 2026-12-24T12:32Z The final Linux arm64 trial passed all 864 applicable cases with two skipped. I reconstructed the five changes in order and verified tree dae12d409 before signing 080c3257c. All 849 original tests and 15 additions ran once.
  - The hidden Open and Save bus check from T1440 also matched on this revision. This is controller coverage. The combined hosted run will follow T1426.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z T1426 landed in 6f1f9640f. Its entire Apps tree matches the parent of the signed build 080c3257c. Pushed that branch at 12:38 UTC for one run on both Linux targets. The wait ends at 13:38 UTC.
- 2026-12-24T12:38Z blocked: Run 51586620078 on 080c3257c started 12:38:02 UTC. Both Linux results and the Apps tree comparison are due by 13:38 UTC.
- 2026-12-24T13:02Z Run 51586620078 on 080c3257c passed all 65 Files cases on arm64. All three racing first frames showed the intended 20 rows. The x86_64 results are pending.
- 2026-12-24T13:18Z The x86_64 jobs now match arm64. On each target 864 app cases passed, including all 128 additions, with two no-helper cases skipped. Both behaviour jobs reported the same 65 Files cases. All three racing first frames per target showed the 20 intended rows. The remaining workflow checks are still running.
- 2026-12-24T13:21Z Read all 34 jobs of run 51586620078. 24 passed and ten were intentionally skipped.
  - arm64 unit 159443898846 and behaviour 159443898891, x86_64 unit 159454784124 and behaviour 159454784326 each passed 864 Apps checks with two deliberate skips and the same 65 Files window cases. All 128 added cases ran once on each architecture.
  - Reconstructed the tree from all five signed changes. The result matched 080c3257c and its Apps tree matched main at efb00ccaa.
- 2026-12-24T13:21Z unblocked
- 2026-12-24T13:21Z checked: Run one combined build on top of the accepted Files revision, inspect the two Linux targets and check what reached main. Keep pending design and selection policy separate.
- 2026-12-24T13:21Z done

## Result

The five Files changes landed in efb00ccaa. The Apps tree matches the tested revision 080c3257c. No persistent cache was added.
