---
id: T2126
title: Software — Check catalog reader shutdown inside a Linux app worker
status: done
owner: apps-reader-linux
area: apps
created: 2026-12-27
updated: 2026-12-27T16:29Z
parent: T2069
---

## Goal

Kit normally runs app JavaScript in a worker. Compare a reader started there with one started by a shorter-lived parser worker inside it.

Use the existing Linux checkout reader and generated inputs. Check stopping the parser while the app remains open, canceling the import and losing the app worker.

Keep receipts of exit and collection separate. Leave the signed app and its service checks to T2069.

## Done when

- [x] Compare both owners, include a completed retry and confirm the observer leaves no processes. State what is simulated.
- [x] If an exited child stays in the process table, identify which context can collect it and what to check with Kit. Give a reproducible trial.

## Log

- 2026-12-27T16:24Z started: Comparing a parser worker and its parent app worker as owners of the same generated Linux catalog read. Checking both exit and collection from outside Node.
- 2026-12-27T16:24Z Kit’s default launch holds the main thread in the drawing loop. I will keep its JavaScript blocked in the simulation and check the parent of each helper.
  - The arm64 Linux reader source, manifest, lock and test match T2070 at 9bfb635d2. The replay will also verify the cached binary digest.
- 2026-12-27T16:26Z The live Linux app worker collected its own helper when the parser ended. When the launching worker itself ended, the stopped child remained in the process table. The independent observer collected it only after Node exited.
  - Checking a separate long-lived worker as a control. Its first replay showed that closing the child handle can precede the parser’s last acknowledgment, so the control now waits for both.
- 2026-12-27T16:28Z I replayed all 15 combinations in the existing arm64 Linux guest. The owner that survived the interrupted import collected its child. A stopped parser left its own child as a zombie through the next successful import.
  - The app worker cleared its own helper in 0.70 ms after parser loss. The separate worker cleared its helper in 1.44 ms after app worker loss. The observer found no processes left after host exit.
  - Sent Kit the result. The simulated blocked host represents a visible window after JavaScript stops. An actual Kit session and installed sandbox remain for T2069.
- 2026-12-27T16:28Z Three arm64 Linux checkout replays tracked 45 real helper processes. All exited. The retry completed in every case. The blocked Node launch thread simulated an open Kit window.
  - Parser ownership left a zombie after every parser loss. It stayed through the retry. App worker ownership collected the helper after parser loss. Both left zombies after the app worker ended.
  - A separate worker that owned the child and watched the app port collected it in both cases. The observer adopted the nine zombies only after Node ended and verified no children remained.
- 2026-12-27T16:28Z checked: Compare both owners, include a completed retry and confirm the observer leaves no processes. State what is simulated.
- 2026-12-27T16:29Z Linux reported two kills and seven ordinary failures among the nine unreaped children. The observer could collect those children only once Node exited.
  - A live worker holding the child handle collected it after either loss. Ask Kit to check collection while a visible window keeps its host alive. Check the windowless exit separately.
  - Replay with sh build/t2126/replay. This used the checkout reader and simulated the thread layout and publication marker. Signed package, launcher and service checks remain in T2069.
- 2026-12-27T16:29Z checked: If an exited child stays in the process table, identify which context can collect it and what to check with Kit. Give a reproducible trial.
- 2026-12-27T16:29Z done

## Result

All 45 Linux readers exited. Nine stayed in the process table until their host exited because their owning worker had ended. A separate worker that stayed alive collected them in both failure cases.

Retries succeeded. The trial used a real arm64 helper and a simulated app with generated inputs. Kit has the evidence for the installed tests in T2069.
