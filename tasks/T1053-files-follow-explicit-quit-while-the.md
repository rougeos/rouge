---
id: T1053
title: Files — Follow explicit Quit while the first transfer is being prepared
status: in-progress
owner: Files history agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:17Z
parent: T856
---

## Goal

T1035 found a request still checking the folders when the last browser closed. Closing the browser keeps Files alive. An explicit Quit can instead end the session. Check whether the first operation can start after Quit was accepted but before Files learns it is ending.

Follow the real Files queue and the Kit T858 lifecycle as far as possible with generated files. Compare a request still waiting for identity with an admitted operation. Keep the design sample and the policy in D524 unchanged.

## Done when

- [ ] Compare closing the browser with explicit Quit before admission, after admission and during handoff. Resolve a held folder check before and after teardown. Track admission, dispatch, unfinished work, Quit and final source and destination.
- [ ] Exercise both copy and same-volume move. Include Stop, Finish and a canceled Quit when offered, a fresh action after cancellation and a late reply. Never replay or roll back a committed operation.
- [ ] Separate real Kit behavior from any simulated interval. Record the narrowest remedy if needed and the limits of the evidence. Use only generated fixtures.

## Log

- 2026-12-23T21:16Z started
- 2026-12-23T21:17Z Files requires the worker-thread launch mode. T858 checks the held summary in the renderer, then cleanup releases the bus name and sends a nonblocking closing event to JavaScript. Those are separate events. At 2307dd7cf the queue has no host installed by startFiles and no transfer action wired in production. Comparing current startup and a controlled queue-to-T858 binding.
