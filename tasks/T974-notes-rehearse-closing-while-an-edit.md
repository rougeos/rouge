---
id: T974
title: Notes — Rehearse closing while an edit cannot be saved
status: in-progress
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:49Z
parent: T496
---

## Goal

A real SQLite lock in T969 showed that closing the editor before a successful Retry discards the only copy of the latest edit. Try Kit’s existing unfinished work support with the Notes controller in isolation.

Separate a normal close and Quit from forced shutdown or an update. Do not write a second copy of private text outside the library, silently duplicate a note, or add another storage mechanism. Keep the current preview unchanged.

## Done when

- [ ] Reproduce the loss with a generated library. Try a normal close, a repeated Quit, an intervening edit and a successful Retry. Verify the latest saved text on reopening.
- [ ] Check a changed revision, refusal during recovery, cancellation of Quit, two readers and an unrelated reader closing. End the protection only when all drafts are accounted for. No titles or contents in the public work summary.
- [ ] Record what the current Kit interface can cover and what a forced exit can still lose. Keep the question design, actual session checks and any new storage choice separate.

## Log

- 2026-12-23T18:49Z started
- 2026-12-23T18:49Z Reading Kit at 043237a22 and Notes at 6dd77e8ca. Notes ends with its one window. Kit routes both last-window close and Quit to one handler when work is registered. Comparing a post-render report with a report at rejection, plus ordinary and forced endings on generated SQLite data.
