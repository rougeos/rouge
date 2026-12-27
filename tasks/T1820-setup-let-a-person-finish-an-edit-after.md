---
id: T1820
title: Setup — Let a person finish an edit after an uncertain save
status: done
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T1816
---

## Goal

The setup trial in T1816 keeps the draft when a helper took a keyboard change and exited before replying. After reconnect the saved and active choices may match. A current value alone cannot say if an earlier delayed call could still change the keyboard. Keeping Apply disabled indefinitely strands the person.

For example, a person wants to select a different keyboard before creating the first account. Language uses the same service. A time zone change can proceed separately. See OS T1775 and Kit T1780.

## Done when

- [x] Explain to Apps what a caller can observe to safely accept a fresh reading or offer another explicit edit after a timeout and after a new helper starts. Cover a delayed result and loss of the service owner. Keep unknown distinct from refused or unsent.
- [x] Give a repeatable generated example. If a caller lacks the information, agree the smallest change with OS and Apps and verify it. Never submit an edit again automatically.

## Log

- 2026-12-26T22:40Z assigned: t1774-keyboard-layout
- 2026-12-26T22:40Z The rule is told to Apps: unknown locks nothing; what the disk's list shows may be accepted, also after a new helper started; another edit has its own end; a call that comes late shows in the live values; one comparison before the account is created closes it, not a wait. It goes into the package's README with a generated example, on T1780's branch.
- 2026-12-26T22:41Z started
- 2026-12-26T22:42Z Settled with OS and Apps. A change that was sent can still come for 25 seconds at the most (the permission check), so there is a time after which a reading is final.
  - A press is free at once, and what is shown is always the reading.
  - After an uncertain end the page says saved when the disk has the value and nothing earlier can still come. The helper says the second in one new reading, isSettled; no page counts seconds.
  - A normal page does not look at it.
- 2026-12-26T22:43Z The entry before this one is taken back: OS holds the simpler rule to be safe, and it is. No new reading and no waiting. Saved means what the disk's list shows now; a lost change can come 25 seconds later at the most, which is why one comparison before the account is created is enough.
- 2026-12-26T22:47Z THE RULE, definitive (Kit names it; OS and Apps agreed). It replaces every entry above.
  - There is no new reading, no waiting and no counting of seconds.
  - A press is free at once, also after an uncertain end. Nothing is sent again by itself.
  - Saved means that the disk's list shows the value now, also for a helper that has just started, and whatever end the call had.
  - The end of a write is about the latest press only, so a page compares the list with the person's last choice and does not decide by the end.
  - Before the setup leaves the computer's part, it compares all three once more and shows what differs.
  - Why it is safe: a lost change can come 25 seconds later at the most (the permission check), and then the list shows it.
- 2026-12-26T22:48Z Read and accepted at 157040757: the README's rule in six points, the example, a stand-in that can tell a late value, and three checks, each seen red with its fault. Taken into the next build.
- 2026-12-26T22:48Z checked: Explain to Apps what a caller can observe to safely accept a fresh reading or offer another explicit edit after a timeout and after a new helper starts. Cover a delayed result and loss of the service owner. Keep unknown distinct from refused or unsent.
- 2026-12-26T22:48Z checked: Give a repeatable generated example. If a caller lacks the information, agree the smallest change with OS and Apps and verify it. Never submit an edit again automatically.
- 2026-12-26T22:50Z Accepted by the coordinator at 157040757 for the next joint build, with T1780.
  - Package tests on both types (gh-52020182777 arm64, gh-52020391934 x86_64): 147 pass, 1 skipped, 1 fail. The red line is main's own, the interface file's copy, which lands with T1744; the three cases of after unknown pass on both.
- 2026-12-26T22:50Z checked: Explain to Apps what a caller can observe to safely accept a fresh reading or offer another explicit edit after a timeout and after a new helper starts. Cover a delayed result and loss of the service owner. Keep unknown distinct from refused or unsent.
- 2026-12-26T22:50Z checked: Give a repeatable generated example. If a caller lacks the information, agree the smallest change with OS and Apps and verify it. Never submit an edit again automatically.
- 2026-12-27T00:45Z done

## Result

On main in c2607f420. The README's part After unknown says what a caller may rely on: nothing is sent again by itself, and saved means what the disk's list shows now.
