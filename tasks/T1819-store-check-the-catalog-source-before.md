---
id: T1819
title: Store — Check the catalog source before Search and Install use it
status: queued
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:39Z
parent: T1766
---

## Goal

The seventh OS build at 044cf6c97 combines the actual source mark reader with Kit build 33 and the individual Updates fix. Prepare the T1799 changes on that tree for review. Stop a source replacement from presenting its old catalog or accepting Install on a disputed listing.

Use one refresh controller across Store windows. Keep another verified source usable. OS T1765 must land before integration into Kit.

## Done when

- [ ] Review the combined change against the actual source reader. Exercise two windows, a delayed result, a failed refresh, an older service and unchanged catalog bytes after replacement. Confirm that nothing can install from a disputed result and count refresh attempts.
- [ ] Check Store types, structure, Kit service decoding and Store tests in a clean offline install. Provide the local signed change, the test results and remaining installation steps for coordinator review.
- [ ] After OS T1765 lands, compare the combined tree and read the Store results on both Linux targets before landing. T1766 tracks the installed service separately.
