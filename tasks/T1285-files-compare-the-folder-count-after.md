---
id: T1285
title: Files — Compare the folder count after Back with and without a focus change
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T06:36Z
blocked: Waiting for gh-51528077704. Previous trial took five minutes. Check by 06:53 UTC.
parent: T1105
---

## Goal

T1278 still heard three rows instead of five after returning Home with Back. Opening the one-item folder earlier in the same trial gave the right count.

Check both directions in the same Files process. Record when the table gains focus and when it reports new attributes. Keep ordinary navigation several seconds apart. Use only the generated test seat and the existing checked inputs.

## Done when

- [ ] Compare the same destination after Back with focus on the table before entering it. Include one and five rows, actual selection and action results, and the relative order of the observed signals.
- [ ] Report silent or stale counts and any inconsistent observations to Kit T1226. Keep the original failure detectable. Do not treat the hosted trial as installed verification.

## Log

- 2026-12-24T06:34Z started
- 2026-12-24T06:34Z The T1278 signal counts preserve the order of first occurrence. After Back, entering Change produced child additions, table focus, then the table attribute change. The log cannot separate render commits. Kit T1226 is changing that order. Use the next candidate for the paired check.
- 2026-12-24T06:34Z blocked: Waiting for the revised Kit T1226 proposal to verify both directions without repeating the same failed build.
- 2026-12-24T06:35Z unblocked
- 2026-12-24T06:35Z Kit has pushed 1db42e37d. The Files and dependency trees match the previous trial. Check both original folder entries and then reverse the focus conditions in the same process.
- 2026-12-24T06:36Z The original stale count and missing or mixed counts at any of the four arrivals fail the local controls. Started gh-51528077704 on arm64 at 1db42e37d with the original visits, then each folder under the opposite focus condition.
- 2026-12-24T06:36Z blocked: Waiting for gh-51528077704. Previous trial took five minutes. Check by 06:53 UTC.
