---
id: T1976
title: Settings — Apply just the account fields a person edited
status: done
owner: Settings account agent
area: apps
created: 2026-12-27
updated: 2026-12-27T06:23Z
parent: T498
---

## Goal

The stage one account interface in T1813 makes leaving a choice alone different from choosing the computer’s default. Check the Settings side using the published Change method and invented accounts while Kit T1830 builds the reader.

Keep the language in use separate from the one that takes effect next sign-in. Preserve a blank keyboard variant in the first of two layouts. Use only generated data. No live account reads or writes.

## Done when

- [x] Demonstrate an edit of a single field, an explicit reset and an unchanged form. Keep unrecognized reply fields out of the request. Account for a keyboard with more than one layout.
- [x] Cover an edit overtaken by a newer reading and an answer lost after submission. Review any gaps with Kit or OS without building a second account client.

## Log

- 2026-12-27T06:16Z started: Compare Settings drafts with the published stage one Change contract. Use generated readings and a recording fake only.
- 2026-12-27T06:16Z The stage one interface names only the revision and edited fields in Change. The selected account ID and all unrecognized fields must stay out.
  - I will compare the Settings draft with the local Kit reader at 913b1c1b7 and check how a refresh completes when the saved values stay the same.
- 2026-12-27T06:18Z The first six generated cases passed. Change for a two-layout keyboard carried layout us,ch and variant ",fr" in one request. A plain layout kept its name. A display-only edit did not echo new file or reply fields.
  - I am checking the shorter spelling for two plain layouts and a lost reply followed by an identical read.
- 2026-12-27T06:20Z The passive list reader deliberately skips duplicate values. After a lost Change reply the next read can be identical, so a form waiting for a changed value can wait forever.
  - I sent the revision 7 example to Kit. The T1830 agent proposes waiting for a fresh reading on the active list before returning a result, even if the reading is unchanged. That part is still planned.
- 2026-12-27T06:21Z My initial comparison turned two plain layouts with a blank variant into a comma. The corrected model compares each position, treats missing trailing variants as plain and preserves the saved spelling on unrelated edits.
  - The Kit follower read identical revision 8 twice, notified once and resolved refresh. The T1830 piece 2 promise can therefore end after refresh without a second notification.
  - Two repeats with this ordering passed the scoped type check and twelve comparisons. The fake held newer edits, kept a lost response unknown and never retried it automatically.
- 2026-12-27T06:23Z I repeated the type check and all twelve comparisons. Kit confirmed the T1830 plan. A call waits for a fresh read on an active list even if the values are identical. An unknown outcome stays unknown.
  - The trial used the proposed reader with generated data and simulated completion of the call. Check real calls when the second part of T1830 is available.
- 2026-12-27T06:23Z checked: Demonstrate an edit of a single field, an explicit reset and an unchanged form. Keep unrecognized reply fields out of the request. Account for a keyboard with more than one layout.
- 2026-12-27T06:23Z checked: Cover an edit overtaken by a newer reading and an answer lost after submission. Review any gaps with Kit or OS without building a second account client.
- 2026-12-27T06:23Z done

## Result

Settings can submit just the revision and changed fields, preserve newer drafts and finish checking a lost reply without retrying. The sample exposed an unnecessary keyboard write and now avoids it. No change to the OS interface is needed.
