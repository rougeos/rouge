---
id: T1862
title: Files — Distinguish an open recovery copy from one still waiting
status: done
owner: Files recovery agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:21Z
parent: T1155
---

## Goal

The owner chose in D535 to let an authorized recovery copy finish on its open source after removal or reinstallation. Check where the actual Files transfer code can make that distinction if a second copy has not opened its source yet.

Use generated data and recording operations only. Trace loss of editing rights separately from a changed installation. There is no live app removal service in this trial.

## Done when

- [x] Follow the actual transfer and source lifetime through a queued request, a pending open, an active copy and a published result. Compare removal and reinstallation under the same ID with a change to edit permission alone.
- [x] Show where a second copy would need fresh confirmation and where the first must keep its original file. Give a bounded replay or a source trace if a missing service prevents it. Separate the current guarantees from a private proposal and name any concrete dependency.

## Log

- 2026-12-27T00:14Z started
- 2026-12-27T00:16Z The queued request holds the source item and both folder identities. Files reopens the folders and gives Kit the source by name and expected identity. I am tracing where Kit opens the file and comparing requests on either side of that point.
- 2026-12-27T00:16Z Kit duplicates the folders before returning the promise. Its worker opens and checks the source later and uses that same file through the copy. The first cancellation check in that worker follows the open, and shared copies have no progress callback. I will compare the two states before progress with a recording operation.
- 2026-12-27T00:18Z The private replay bundles the Files queue and producer plus Kit’s JavaScript copy and identity helpers. A recording host supplies generated answers. One unrelated request occupies the second slot so the other recovery request can actually wait.
- 2026-12-27T00:18Z Twenty generated cases used the real queue, producer and Kit JavaScript helpers. All 79 simulated folder pins closed. A pending worker and one holding the checked file produced identical public rows before progress. Both showed discovering with zero bytes.
  - With unchanged item and folder identities, the ordinary waiting request could open after removal with data kept or a same-ID reinstall. Canceling a still-waiting row prevented that. A saved waiting snapshot can also cancel an already-open attempt after it starts. Edit-off alone left both read-only copies available in the comparison.
- 2026-12-27T00:18Z checked: Follow the actual transfer and source lifetime through a queued request, a pending open, an active copy and a published result. Compare removal and reinstallation under the same ID with a change to edit permission alone.
- 2026-12-27T00:20Z Added explicit fresh admission after removal and reinstallation. Both runs agreed across 23 cases. All 97 generated folder pins closed. A late collision kept the existing name, and a late Stop after publication left copied as the result.
  - Retry and Keep Both start new lookups. Recheck the confirmed association before each attempt. OS T770 and Kit T1331 must distinguish retained and replaced installations. Kit needs a way to use the same checked open source or retire only an unopened attempt at acquisition. Public progress cannot do this.
  - The private replay uses recording operations only. T1155 still needs the real integrated check.
- 2026-12-27T00:20Z checked: Show where a second copy would need fresh confirmation and where the first must keep its original file. Give a bounded replay or a source trace if a missing service prevents it. Separate the current guarantees from a private proposal and name any concrete dependency.
- 2026-12-27T00:21Z I read the native worker and queue, checked the evidence and replayed all 23 generated cases. Every result matched, including 97 closed folder pins. Two identical rows before progress require different treatment. The worker opens the file later than dispatch.
  - T1865 asks Kit how to tie approval to the original open file. OS and Kit received the case. T1155 still requires installed verification.
- 2026-12-27T00:21Z done

## Result

The current queue cannot identify an open source from progress. A waiting copy, Retry or Keep Both can reopen the name after reinstall when the file and folder stay the same. This is a generated comparison of the ordinary queue. The app data feature has no live service yet.
