---
id: T1326
title: Files — Check caller feedback for refused folders through both launch paths
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:01Z
parent: T632
---

## Goal

Check D504 as Kit changes how external launchers start Files in T1315. Follow Show in Files, a desktop entry and the direct bus request through the current code and the proposal.

Keep the caller that expects an answer distinct from a launcher that returns immediately. Identify where Files can still decline and what reaches the person. The installed trial belongs to OS T1325.

## Done when

- [ ] Compare current and proposed behavior for a folder in Home, a folder outside it and a mixed request. Include an existing browser and a cold start. Check that a refused request cannot change a browser.
- [ ] Give Kit and OS the smallest remaining case for a real launcher. Distinguish observations with the actual code from predictions and do not change the scope of accepted folders.

## Log

- 2026-12-24T07:58Z started
- 2026-12-24T07:59Z Confirmed that the image test G8 currently requires the outer gio command to report the refusal. Asked OS and Kit to preserve an explicit reason on a caller that waits, then check what the helper and browser do separately. The exact launcher result remains under review.
- 2026-12-24T08:00Z The coordinator of kit holds T1315 for this: D504's error must reach a caller that waits. The comparison of both entries is measured there.
- 2026-12-24T08:01Z Kit held the proposed entry change. Preserve the caller’s original refusal with the reason and keep the image check. Kit is measuring what callers receive. Apps is tracing what reaches Files and whether its window changes.
- 2026-12-24T08:01Z G8 waits for a Home refusal through gio open. Tracing the native check separately from the later Files browser response and rehearsing the latter on generated folders.
