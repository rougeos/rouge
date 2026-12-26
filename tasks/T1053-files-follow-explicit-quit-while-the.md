---
id: T1053
title: Files — Follow explicit Quit while the first transfer is being prepared
status: done
owner: Files history agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:21Z
parent: T856
---

## Goal

T1035 found a request still checking the folders when the last browser closed. Closing the browser keeps Files alive. An explicit Quit can instead end the session. Check whether the first operation can start after Quit was accepted but before Files learns it is ending.

Follow the real Files queue and the Kit T858 lifecycle as far as possible with generated files. Compare a request still waiting for identity with an admitted operation. Keep the design sample and the policy in D524 unchanged.

## Done when

- [x] Compare closing the browser with explicit Quit before admission, after admission and during handoff. Resolve a held folder check before and after teardown. Track admission, dispatch, unfinished work, Quit and final source and destination.
- [x] Exercise both copy and same-volume move. Include Stop, Finish and a canceled Quit when offered, a fresh action after cancellation and a late reply. Never replay or roll back a committed operation.
- [x] Separate real Kit behavior from any simulated interval. Record the narrowest remedy if needed and the limits of the evidence. Use only generated fixtures.

## Log

- 2026-12-23T21:16Z started
- 2026-12-23T21:17Z Files requires the worker-thread launch mode. T858 checks the held summary in the renderer, then cleanup releases the bus name and sends a nonblocking closing event to JavaScript. Those are separate events. At 2307dd7cf the queue has no host installed by startFiles and no transfer action wired in production. Comparing current startup and a controlled queue-to-T858 binding.
- 2026-12-23T21:18Z Real generated Linux copy and same-volume move both ran. In the modeled Quit interval, releasing the held source check before closing let the operation announce after acceptance and commit. Delivering closing first left both destinations empty. Browser closure alone preserved the transfer. T858 wiring requested Stop and Finish for admitted work. Native reply held after commit preserved both results.
- 2026-12-23T21:19Z checked: Compare closing the browser with explicit Quit before admission, after admission and during handoff. Resolve a held folder check before and after teardown. Track admission, dispatch, unfinished work, Quit and final source and destination.
- 2026-12-23T21:19Z checked: Exercise both copy and same-volume move. Include Stop, Finish and a canceled Quit when offered, a fresh action after cancellation and a late reply. Never replay or roll back a committed operation.
- 2026-12-23T21:19Z 80 generated Linux arm64 cases passed. Direct copy and same-volume move each kept their committed result when Stop arrived before the reply. Finish let each dispatched job finish. Cancel allowed a fresh second operation. A delayed Quit question arriving after work cleared called quit once.
  - In a modeled acceptance-to-closing interval, throwing on first announcement still dispatched both operations. A modeled admission refusal dispatched neither. Short timer sweeps varied with scheduling and are not desktop latency or incidence estimates.
- 2026-12-23T21:20Z The narrow gap is a renderer decision concurrent with worker completion, not reentrant JavaScript inside enqueueAll. The guest models acceptance separately from delivery. It cannot measure the installed interval or a real process exit.
  - Recommend connecting the queue at session scope and ordering the first work registration atomically against Quit in Kit, with an explicit refusal before dispatch if Quit already won. Keep last-browser closure independent and never retry a committed transfer. Replay and evidence ready for Apps review.
- 2026-12-23T21:20Z checked: Separate real Kit behavior from any simulated interval. Record the narrowest remedy if needed and the limits of the evidence. Use only generated fixtures.
- 2026-12-23T21:20Z blocked: Waiting for Apps review of the Quit ordering trial and coordination with Kit.
- 2026-12-23T21:21Z done

## Result

Reviewed the 80 Linux arm64 records, the Files queue and the Kit shutdown path. When the test host delayed the closing notice, a first copy and a first move could both commit after it accepted Quit. Refusing the first work announcement before dispatch prevented both. The desktop interval remains unmeasured.

Kit T1055 covers ordering the announcement against Quit. Files still needs to connect the queue to the host. Closing the last browser stays independent.
