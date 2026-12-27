---
id: T2008
title: Settings — Preserve a newer profile edit through a temporary list failure
status: done
owner: Settings account reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:35Z
parent: T2005
---

## Goal

In T2005 a temporary failure to read the account list discarded a newer edit to the person’s name. Correct the trial form and check how Settings can keep the edit for review after the list returns. Keep this work separate from the open design. Use ordinary generated profile fields only.

## Done when

- [x] Demonstrate the lost edit with the old form, then compare recovery for the same account, a different account and a change of permissions. Include a late success and a lost answer. Do not send an edit automatically.
- [x] Review the corrected form, repeat the original checks and document what the caller can safely recover.

## Log

- 2026-12-27T08:32Z started: Repeating the two T2005 loss cases with generated data and checking what an ordinary draft can safely recover when the list returns.
- 2026-12-27T08:32Z Confirmed both T2005 failures. Starting from revision 8, an in-flight change followed by a newer name edit, then either unknown or noService, left the old form unavailable with an empty draft even after revision 9 returned. Each case sent one request.
- 2026-12-27T08:34Z The corrected private model passed 27 cases, including both previous loss sequences. It hides ordinary edits during the gap, ignores editing and Apply while unavailable, and requires fresh review for the same usable account. A different ID or loss of change permission at the same revision retires that form.
  - Late success and lost answers each kept the newer name. Replaying the old callback with another edit in flight left that work intact. Only an explicit review of the current reading followed by Apply sent the new revision.
- 2026-12-27T08:34Z checked: Demonstrate the lost edit with the old form, then compare recovery for the same account, a different account and a change of permissions. Include a late success and a lost answer. Do not send an edit automatically.
- 2026-12-27T08:35Z Both normal-pressure repeats reproduced the two losses with the old form and passed all 27 corrected cases. The first 15 had the same events and request counts as T2005. Only the two intended recovery outcomes changed.
  - The trial keeps the last review separate from the highest seen or acknowledged revision. Lower readings stay hidden. A person must review the current reading before a recovered edit is eligible for Apply, even if the revision is unchanged.
  - Replay with bash build/t2008/replay. The notes describe the in-memory scope, simulated callbacks and open questions about prolonged outages. The installed service and interface remain untested.
- 2026-12-27T08:35Z I read the form and test bindings, reproduced both original losses and repeated the 27 corrected cases. Revision 9 returning before a late answer kept the newer edit. Review of that reading after revision 10 arrived could not submit the edit. Only an explicit review and Apply on the current account sent a change.
  - The draft belongs to the open form. No persistent copy, long outage, account service or actual Settings page was tested.
- 2026-12-27T08:35Z checked: Review the corrected form, repeat the original checks and document what the caller can safely recover.
- 2026-12-27T08:35Z done

## Result

Both lost edits recovered in the trial. During a gap the form hides the edit. It offers review only for the same account with permission to make the change and a current reading. A different identity, lost permission or closing the form retires the draft. No automatic retry occurred.
