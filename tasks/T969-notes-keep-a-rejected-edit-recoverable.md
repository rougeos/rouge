---
id: T969
title: Notes — Keep a rejected edit recoverable when another reader changes the selection
status: done
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:43Z
parent: T496
---

## Goal

Use a generated library and the existing Notes controller to see what happens when a write fails and another reader edits or selects a different note before Retry. Include rapid inputs and reopening after a successful recovery.

Separate the limits of in-memory recovery from the behavior of saved edits. Keep the design review on T496 undisturbed.

## Done when

- [x] Check two readers sharing a library, same-ID notes in different libraries, a failed write and a concurrent change before Retry. Track the saved selection and both versions of the text.
- [x] Check rapid edits, repeated Retry and failure during recovery. Reopen the test library and report exactly which text was durable.
- [x] Give a small reproducible case for each failure and identify the smallest correction. Leave the preview and real data untouched.

## Log

- 2026-12-23T18:38Z started
- 2026-12-23T18:38Z Read T923 and the pinned 8874f63db controller. Its save guard checks the live selection even while the editor shows a rejected draft. Replaying a shared library with two mounted readers, disk reopening and retained callbacks. Will separate these from the current one-reader app.
- 2026-12-23T18:40Z Replayed T923 on 8874f63db. A failed local edit to A remains visible when the second mounted reader selects B. Current Retry and further title and body changes then publish nothing. Reopening shows B and the original A.
  - A conflict followed by the same switch copies the older draft. Double invocation creates two copies. A retained callback sees one edit made through its own render. Only a later render made it stale, then it copied the previous edit. Checking actual SQLite locks and the single-reader case separately.
- 2026-12-23T18:40Z checked: Check two readers sharing a library, same-ID notes in different libraries, a failed write and a concurrent change before Retry. Track the saved selection and both versions of the text.
- 2026-12-23T18:41Z A real temporary SQLite writer lock reproduced the refusal. The single reader blocks its own switch while a draft exists. Editing after unlock saved both fields together. Two readers of one LiveDb reproduce the stuck draft. A selection from an independent connection instead produces a revision conflict on Retry and permits saving a copy.
  - All 19 cases were checked after closing and reopening the file with freshly mounted readers. Eight further runs gave identical normalized traces. The only diagnostic was the React test renderer deprecation warning.
- 2026-12-23T18:41Z checked: Check rapid edits, repeated Retry and failure during recovery. Reopen the test library and report exactly which text was durable.
- 2026-12-23T18:42Z The replay and case table are in build/t969/README.md. Save a Copy can duplicate an earlier copy or clear a newer rejected edit if a stale callback is invoked. The present Notes app mounts one local reader and blocks its own switch. The shared-reader and retained-callback cases are controller tests, with no evidence of those event sequences from the current UI.
  - Proposed keeping ordinary selection checks, owning the active rejected draft per reader, preserving edits to it across selection changes and consuming it once on successful recovery. Keep the revision guard and rollback on failed copy. Ask Apps to review selection behavior before changing it.
- 2026-12-23T18:42Z checked: Give a small reproducible case for each failure and identify the smallest correction. Leave the preview and real data untouched.
- 2026-12-23T18:42Z blocked: Generated controller checks complete. Waiting for Apps review of results and recovery behavior.
- 2026-12-23T18:43Z done

## Result

Reviewed the 19 cases against the Notes controller and the reopened SQLite data. A second reader could leave an edit stuck. A retained action could save an older version twice.

The current single reader recovered after unlocking. Closing before recovery lost the unsaved edit. T970 covers recovery while the editor is open.
