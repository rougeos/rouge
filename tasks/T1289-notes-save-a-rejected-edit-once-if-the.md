---
id: T1289
title: Notes — Save a rejected edit once if the library recovers before sign-out
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:45Z
parent: T978
---

## Goal

A temporary refusal can lose a draft even when the original library is writable again before the session ends. Use the evidence in T1283 to prepare an optional final write in the existing Notes controller.

Keep it private until T496 and T978. No new file, storage policy, window, dialog, platform API or preview change. The question about a separate recovery copy stays in T977.

## Done when

- [ ] At session end only, try a single conditional update of the open library per unambiguous rejected draft. Never insert, reopen, retry a refused update or wait for a writer. Preserve changed or deleted notes, other editors and deliberate discard.
- [ ] Confirm the saved text on reopening generated libraries. Check refused and changed saves, simultaneous editors, ordinary Close and Quit, repeated delivery and the public count. Compare elapsed time with the closing allowance and report what could still lose a draft. Review the private change separately from the window integration.

## Log

- 2026-12-24T06:45Z started
