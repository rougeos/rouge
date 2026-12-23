---
id: T978
title: Notes — Protect a rejected draft before the next render
status: in-progress
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:58Z
parent: T496
---

## Goal

Prepare the nonvisual part of ordinary Close and Quit protection on the Notes work branch. Use the existing Kit unfinished work contract. Report a rejected edit immediately, before any React commit. Keep text, names and error details out of the public summary.

T977 is separate. Add no new storage, closing action, visual change or registration in a running preview. Let the later question design supply the interaction.

## Done when

- [ ] Check a same-turn Quit, cancellation, failed recovery, two readers and a successful final Retry against the real controller with a controlled host. Use only a localized count. A clean editor does not register anything.
- [ ] Keep the pending decision current and avoid repeated prompts. Closing a clean reader must not clear a different draft. Recheck the original Notes cases, including double recovery and dead handlers.
- [ ] Review the controller and keep window integration with T496. Verify both targets and the landing after design review.

## Log

- 2026-12-23T18:56Z started
- 2026-12-23T18:56Z The T970 base predates Kit setUnfinishedWork. Planning an optional process-level callback compatible with today’s Kit function, exercised under a controlled host with the current Kit source in scratch. No handler or unanswered Quit will be installed by the preview or app.
- 2026-12-23T18:58Z The optional tracker passed all 15 controller checks on the original branch with a controlled host. Strict Notes types passed. Ran on macOS and through the shared Linux arm64 lock. Added a missed-notification case. An old work callback can repeat a failed clear without re-opening a question or changing the save.
  - Replaying against the actual Kit JS module from 9c2c9a3b8 separately. The pinned Notes base has no T858 export.
