---
id: T1918
title: Files — Check Show after folder watch registration fails
status: done
owner: Files request agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:36Z
parent: T1913
---

## Goal

T1913 found that a desktop Show could return unconfirmed when Files cannot register a folder watch. The unchanged code and the selection recovery change gave the same result. Find which check declines the request and whether the user actually sees the selected item.

Compare a stable folder with a changed item and a later local action. Preserve the rule that only the intended row shown in the intended window earns confirmation. Keep the replay private until we understand the cause.

## Done when

- [x] Reproduce or bound the failure without a watch using a generated folder and the existing launcher. Record the request, presentation and answer in order.
- [x] Compare with a working watch, a replacement and superseding navigation. Identify the narrowest correction if needed and what to verify on Linux.

## Log

- 2026-12-27T02:32Z started: Tracing the Show target, selected row and caller response on the existing private JS launcher. Reusing the T1913 bundle and generated folders.
- 2026-12-27T02:33Z A browser subscribing to a folder without a watch starts a second read. During it, the screen may retain its last complete rows while Show’s final check requires a fresh snapshot. Checking which event wins by controlling the read and the frame acknowledgment independently.
- 2026-12-27T02:35Z Reproduced with a generated Work/report.txt and no failed restore. The launcher matches the identities once, raises the window and submits the selected row and its reveal request.
  - A positive acknowledgment while the automatic read is pending finds cache.get("Work") undefined and returns unconfirmed. The same snapshot and selection remain after that read finishes. This checks the submitted frame in a recording host, not native pixels.
- 2026-12-27T02:35Z checked: Reproduce or bound the failure without a watch using a generated folder and the existing launcher. Record the request, presentation and answer in order.
- 2026-12-27T02:35Z Twice through six generated cases. A working watch or a completed unchanged read earned shown. A replacement before matching gave changed without raising the window. A same-name replacement after submitting the frame gave noAnswer. A local Home visit also gave noAnswer and won.
  - After a positive matching frame, wait only for the already pending unwatched read within the request deadline. Detach on abort and recheck the same fresh listing, window, visit, state and single selected row.
  - Linux still needs native identity, visible reveal in the intended window, both read orders, replacement, supersession and cancellation on arm64 and x86_64. Private steps and traces are in build/t1918.
- 2026-12-27T02:35Z checked: Compare with a working watch, a replacement and superseding navigation. Identify the narrowest correction if needed and what to verify on Linux.
- 2026-12-27T02:36Z I repeated all six cases with the browser recorder. The stable target was selected in both orders. A frame acknowledged before the automatic read finished got no confirmation. After the same listing returned it was confirmed. A working watch also succeeded.
  - The two replacement checks and local navigation all stayed unconfirmed or changed, as expected. The host and identity answers are simulated.
- 2026-12-27T02:36Z done

## Result

The unconfirmed Show occurs when an unwatched folder is being read again at frame acknowledgment. A correction can wait for that existing read within the request deadline, then recheck the same listing, visit and selected item. Keep cancellation immediate. Native Linux checks remain.
