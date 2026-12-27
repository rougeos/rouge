---
id: T1918
title: Files — Check Show after folder watch registration fails
status: in-progress
owner: Files request agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:32Z
parent: T1913
---

## Goal

T1913 found that a desktop Show could return unconfirmed when Files cannot register a folder watch. The unchanged code and the selection recovery change gave the same result. Find which check declines the request and whether the user actually sees the selected item.

Compare a stable folder with a changed item and a later local action. Preserve the rule that only the intended row shown in the intended window earns confirmation. Keep the replay private until we understand the cause.

## Done when

- [ ] Reproduce or bound the failure without a watch using a generated folder and the existing launcher. Record the request, presentation and answer in order.
- [ ] Compare with a working watch, a replacement and superseding navigation. Identify the narrowest correction if needed and what to verify on Linux.

## Log

- 2026-12-27T02:32Z started: Tracing the Show target, selected row and caller response on the existing private JS launcher. Reusing the T1913 bundle and generated folders.
