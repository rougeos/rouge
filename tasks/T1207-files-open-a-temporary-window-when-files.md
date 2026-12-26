---
id: T1207
title: Files — Open a temporary window when Files cannot save its place?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T14:19Z
blocked: OS T1632 is measuring the account and disk limits, including the first database write after a snapshot. Keep the saved window model pending those results.
parent: T856
---

## Goal

Files normally remembers each window across restarts (D501). In T1206 it could read Home but opened no browser when the window database was full or busy. That can keep someone from freeing space.

Decide what a new window can offer in this situation. Never overwrite a saved window, substitute a different folder for a failed restore or retry a file operation automatically.

## Choice

When Files can read a folder but cannot save a new window, should it open a temporary window so you can free up space?

I recommend opening the requested folder with a notice that this window will not reopen after a restart. Closing it and opening a new window would try normal saving again. Existing saved windows would stay intact.

Only the window’s place and layout would be temporary. Changes to files would be real.

1. Open a temporary window with a notice
2. Offer a choice between a temporary window and Retry
3. Show the error and offer Retry only

Lean: 1

## Answer

- 2026-12-26T11:23Z wrote: Not sure this will be possible if we drive open windows through reactive UI on the db. Are there other ways we could ensure that we always have a little bit of buffer space for the DB so that small writes never fail?

## Thread

- 2026-12-26T12:08Z agent: OS confirmed there is no reserve today. T1632 is measuring how much room small writes need when either the account or the whole disk fills up, including after a snapshot. One option is a small file in each app’s cache that Kit can release before retrying the database write.
  - I’ll keep windows in the database and report what the tests show. A reserve helps with space. It cannot guarantee every write succeeds.

## Done when

- [ ] Record how Files should handle a new window when the window database is full or busy, including what to do after storage recovers.

## Log

- 2026-12-24T03:48Z started
- 2026-12-24T03:48Z asked: When Files can read a folder but cannot save a new window, should it open a temporary window so you can free up space? I recommend opening the requested folder with a notice that this window will not reopen after a restart. Closing it and opening a new window would try normal saving again. Existing saved windows would stay intact. Only the window’s place and layout would be temporary. Changes to files would be real. (1: Open a temporary window with a notice; 2: Offer a choice between a temporary window and Retry; 3: Show the error and offer Retry only)
- 2026-12-24T04:01Z T1208 reproduced the proposed fallback in 18 controlled cases, including a copy, a Save dialog and returning to normal storage. Existing saved windows stayed intact.
  - An unreadable database and exhaustion of the physical disk remain untested. No fallback ships yet.
- 2026-12-26T11:23Z answered: Not sure this will be possible if we drive open windows through reactive UI on the db. Are there other ways we could ensure that we always have a little bit of buffer space for the DB so that small writes never fail?
- 2026-12-26T12:01Z A small reserve could help with a full account. It cannot guarantee the next write succeeds. SQLite may need space for several pages or wait for another writer. I asked OS what space can stay available for this case. Keep the saved window model while we check.
- 2026-12-26T14:19Z blocked: OS T1632 is measuring the account and disk limits, including the first database write after a snapshot. Keep the saved window model pending those results.
