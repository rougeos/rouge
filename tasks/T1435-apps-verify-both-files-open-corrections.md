---
id: T1435
title: Apps — Verify both Files Open corrections with the current framework
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T12:12Z
blocked: The six reviewed paths are staged and match the 855-test arm64 pass. Waiting for the accepted revision in T1426 before a combined push.
parent: T118
---

## Goal

T1427 and T1432 stop a command using a listing the cache already invalidated. T1434 checks a save after dispatch. Keep the correction for the visible browser and the document controller together.

## Done when

- [x] Check the two reviewed patches with the current framework. Compare the earlier failure, the working command controls and all grouped document cases. Include a relevant correction from review only if warranted.
- [ ] Run one combined build on top of the accepted Files revision, inspect the two Linux targets and check what reached main. Keep pending design and selection policy separate.

## Log

- 2026-12-24T12:11Z started
- 2026-12-24T12:11Z 20a7de653 and 407d7c262 apply to 9c03aea91 without altering its Kit files. The arm64 check passed 855 cases with two expected skips, including the folder and group regressions. The original folder test and four group cases failed without the changes. Review T1434 before the shared build.
- 2026-12-24T12:12Z checked: Check the two reviewed patches with the current framework. Compare the earlier failure, the working command controls and all grouped document cases. Include a relevant correction from review only if warranted.
- 2026-12-24T12:12Z blocked: The six reviewed paths are staged and match the 855-test arm64 pass. Waiting for the accepted revision in T1426 before a combined push.
