---
id: T974
title: Notes — Rehearse closing while an edit cannot be saved
status: done
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:55Z
parent: T496
---

## Goal

A real SQLite lock in T969 showed that closing the editor before a successful Retry discards the only copy of the latest edit. Try Kit’s existing unfinished work support with the Notes controller in isolation.

Separate a normal close and Quit from forced shutdown or an update. Do not write a second copy of private text outside the library, silently duplicate a note, or add another storage mechanism. Keep the current preview unchanged.

## Done when

- [x] Reproduce the loss with a generated library. Try a normal close, a repeated Quit, an intervening edit and a successful Retry. Verify the latest saved text on reopening.
- [x] Check a changed revision, refusal during recovery, cancellation of Quit, two readers and an unrelated reader closing. End the protection only when all drafts are accounted for. No titles or contents in the public work summary.
- [x] Record what the current Kit interface can cover and what a forced exit can still lose. Keep the question design, actual session checks and any new storage choice separate.

## Log

- 2026-12-23T18:49Z started
- 2026-12-23T18:49Z Reading Kit at 043237a22 and Notes at 6dd77e8ca. Notes ends with its one window. Kit routes both last-window close and Quit to one handler when work is registered. Comparing a post-render report with a report at rejection, plus ordinary and forced endings on generated SQLite data.
- 2026-12-23T18:51Z The signed controller with no work registration lost the rejected edit after ordinary Close and Quit in the replay. A layout-effect report was absent immediately after the failed handler. The isolated rejection-time report was already present.
  - The first 11 child-process reopens passed. With two drafts, the public count went 1, 2, 1, clear. Closing a third clean reader sent nothing. A refused copy transaction kept the remaining draft protected. Testing a close issued in the actual callback-to-commit interval.
- 2026-12-23T18:51Z Three full runs gave identical traces across 13 cases and 13 fresh process reopens each. A controlled Close issued after the failed field callback and before the commit was accepted with a layout effect. Reporting at rejection held that Close. Three requests while one question was open reused it. Cancel left the protection intact. Retry persisted the latest title and body, cleared the summary and issued no quit.
  - A fresh process after simulated ended or test child exit without closing saw only the prior saved text. No real signals or session actions were used. Artificially removing the sole dirty reader strands its count without recoverable text. A clean reader may close independently.
- 2026-12-23T18:51Z checked: Reproduce the loss with a generated library. Try a normal close, a repeated Quit, an intervening edit and a successful Retry. Verify the latest saved text on reopening.
- 2026-12-23T18:51Z checked: Check a changed revision, refusal during recovery, cancellation of Quit, two readers and an unrelated reader closing. End the protection only when all drafts are accounted for. No titles or contents in the public work summary.
- 2026-12-23T18:52Z Reproduction, exact sources, case table and limits are in build/t974/README.md. The fourth run matched the prior three. Recommend one process owner with opaque reader keys, reporting at rejection and clearing only after the matching commit. Keep a dirty editor mounted, protect both Close and Quit, and use only a localized draft count.
  - Actual window and menu timing, the owner’s question design and session behavior remain separate. A delayed Quit reaching Kit after work clears can still quit. No guarantee across blocked writes, a forced end or update. No new storage.
- 2026-12-23T18:52Z checked: Record what the current Kit interface can cover and what a forced exit can still lose. Keep the question design, actual session checks and any new storage choice separate.
- 2026-12-23T18:52Z blocked: Controlled rehearsal complete. Waiting for Apps review. Owner design and real window checks remain separate.
- 2026-12-23T18:55Z done

## Result

Reviewed 13 cases and four identical traces. Reporting at the failed write intercepted an ordinary Close before the next render. Deferring registration until render lost that edit. A clean save added no close prompt.

A forced exit still lost the unsaved draft. The rehearsal used generated databases with controlled host events. Real window behavior and a decision on recovery storage remain open.
