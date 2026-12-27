---
id: T2005
title: Settings — Check account edits through Kit’s list refresh
status: done
owner: Settings account reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:24Z
parent: T1976
---

## Goal

Repeat the T1976 account edits using the landed T1830 change call and list refresh on generated records. Check whether Settings can keep newer edits while a reply is delayed or lost. Use only the ordinary account details and Kit’s test support.

Keep the trial separate from installed accounts and the design round. No real service calls or account changes.

## Done when

- [x] Check the exact fields in a name change and a reset, an unchanged form, and a pending call overtaken by a newer reading. Include an unchanged refresh and an unavailable one.
- [x] Review whether completion is distinguishable from a successful refresh, including a lost answer, and record the consequence for the Settings form.

## Log

- 2026-12-27T08:18Z started: Comparing the generated Settings replay with the landed T1830 change call and list refresh. No real service or account is involved.
- 2026-12-27T08:18Z Memory pressure is at warning. Holding the local replay while reviewing the landed list and change contracts.
- 2026-12-27T08:19Z The landed change call waits for the active follower to read again, bounded at two seconds. A fresh but identical read has no second notification. Comparing both situations through the same Kit test bindings with generated data.
- 2026-12-27T08:22Z At normal pressure all 15 generated cases passed through Kit’s list follower and change code. The unchanged forms sent nothing. Name, language reset and keyboard reset sent revision plus only the edited field.
  - A revision 10 reading before a delayed revision 9 success preserved newer edits for review. Lost and stale replies did not cause an automatic retry.
  - Both unavailable readings cleared the newer draft in the private T1976 model. Kit reported the missing reading. The private form retired itself.
- 2026-12-27T08:22Z checked: Check the exact fields in a name change and a reset, an unchanged form, and a pending call overtaken by a newer reading. Include an unchanged refresh and an unavailable one.
- 2026-12-27T08:23Z The 15 cases matched on a second normal-pressure run. After loss, an identical completed read and a read still pending at Kit’s two-second limit both returned notKnown with only revision 8 visible. A delivered success for 9 can also precede reading 9.
  - Finish handling a lost answer without waiting for another notification. Keep edits for review and never retry automatically. Settings would need a separate Kit signal to prove that an identical refresh finished.
  - The private replay and handoff are in build/t2005. Only the list and call code ran against simulated input. No installed service or Settings page was exercised.
- 2026-12-27T08:24Z I read Kit’s refresh and account code and repeated the 15 generated cases on main. The delayed reads let both replies return after about two seconds with revision 8 still visible. An identical completed read also left 8 visible. I sent both examples to Kit.
  - When the list temporarily disappeared, the trial form lost newer edits. Keep ordinary drafts isolated until the same account and its permissions can be checked again. This issue is in the trial model. No installed account was touched.
- 2026-12-27T08:24Z checked: Review whether completion is distinguishable from a successful refresh, including a lost answer, and record the consequence for the Settings form.
- 2026-12-27T08:24Z done

## Result

The call result alone cannot establish that Settings has fresh account details. After a lost answer, keep newer edits for review and avoid an automatic retry. Fifteen generated cases passed using Kit’s landed client. Temporary list loss exposed a draft handling gap in the trial model.
