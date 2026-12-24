---
id: T1289
title: Notes — Save a rejected edit once if the library recovers before sign-out
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:54Z
parent: T978
---

## Goal

A temporary refusal can lose a draft even when the original library is writable again before the session ends. Use the evidence in T1283 to prepare an optional final write in the existing Notes controller.

Keep it private until T496 and T978. No new file, storage policy, window, dialog, platform API or preview change. The question about a separate recovery copy stays in T977.

## Done when

- [x] At session end only, try a single conditional update of the open library per unambiguous rejected draft. Never insert, reopen, retry a refused update or wait for a writer. Preserve changed or deleted notes, other editors and deliberate discard.
- [x] Confirm the saved text on reopening generated libraries. Check refused and changed saves, simultaneous editors, ordinary Close and Quit, repeated delivery and the public count. Compare elapsed time with the closing allowance and report what could still lose a draft. Review the private change separately from the window integration.

## Log

- 2026-12-24T06:45Z started
- 2026-12-24T06:47Z T1283 showed that an ID and revision alone can match a replacement. I will also match the text before the first rejection, selection and original open connection. The optional reporter can share one pass over retained editors at session end. Ordinary Retry may insert a copy, so the final write will use only a conditional update.
- 2026-12-24T06:50Z All 25 controller checks passed with generated SQLite libraries, plus scoped types and controller structure. These include repeated delivery, three libraries sharing a key, a same-turn edit and the count during ordinary Close and Quit. I’m adapting the T1283 separate-process reopen checks to run against the actual controller.
- 2026-12-24T06:52Z The first 52 process-reopen checks passed. An added two-editor teardown exposed a fresh one-draft announcement after ordinary Quit as one reader unmounted. I changed the tracker to retire on every process close. Only an ended session can perform the guarded write.
- 2026-12-24T06:53Z The original passed its 20 checks. The new cases exposed three failures on it. All 25 passed with the patch against both the branch and newer Kit, with scoped types and controller structure.
  - All 58 generated writer and separate reader comparisons passed. Releasing a lock or lifting a SQLite page limit let Notes save the last rejected text. No winner was picked for competing drafts. The remaining draft saved if one editor was deliberately retired.
  - The 29 revised deliveries took 0.260–1.089 ms to acknowledge in JS versus 200 ms allowed. Real delivery and stalled storage remain unmeasured. A persistent refusal, conflicting drafts or missing end event can still lose text. T977 and T978 remain separate.
- 2026-12-24T06:53Z checked: At session end only, try a single conditional update of the open library per unambiguous rejected draft. Never insert, reopen, retry a refused update or wait for a writer. Preserve changed or deleted notes, other editors and deliberate discard.
- 2026-12-24T06:53Z blocked: Awaiting Apps review of the private controller. Keep the window integration and preview with T496 and T978.
- 2026-12-24T06:54Z unblocked
- 2026-12-24T06:54Z Reviewed and signed 0fdad63da on the local Notes branch. Matched the patch and verified its signature. Reran 25 controller checks and all 58 generated reopenings. The longest of 29 revised callbacks took 0.874 ms on this host.
  - Verified the current reader stays on the local library and does not install the tracker. A process ending after ordinary Close or Quit clears the tracker without writing or announcing new work. No separate recovery copy, live registration or preview change.
- 2026-12-24T06:54Z checked: Confirm the saved text on reopening generated libraries. Check refused and changed saves, simultaneous editors, ordinary Close and Quit, repeated delivery and the public count. Compare elapsed time with the closing allowance and report what could still lose a draft. Review the private change separately from the window integration.
- 2026-12-24T06:54Z done

## Result

The private Notes controller can save a rejected edit once if the original library is writable when the session ends. It leaves changed notes and competing edits alone. A disk still full, a lock, a sudden exit or a missed signal can still lose the draft. T978 retains integration and T977 the recovery file decision.
