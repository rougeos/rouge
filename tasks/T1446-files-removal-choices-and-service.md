---
id: T1446
title: Files removal choices and service support
status: done
owner: Files removal agent
area: apps
created: 2026-12-24
updated: 2026-12-26T13:21Z
parent: T771
---

## Goal

Check how the current removal controller distinguishes uncertain size from permission to remove saved data. Keep the question and the two choices for a capable service.

## Done when

- [x] Compare the actual sender with a capable fake, including missing and zero sizes, running apps and an unavailable list.
- [x] Keep confirmation explicit and keep the current service from advertising an unsupported operation. Report any decision that needs the owner before making it.

## Log

- 2026-12-24T12:35Z started
- 2026-12-24T12:36Z D520 requires an explicit choice. The Files spec keeps deleting data unavailable until the service supports it. The current sender refuses deletion but its question advertises it when the data record is missing. The fake models a capable service, including unknown and zero sizes.
  - The requested base also includes the newer cross-window installation checks. I will preserve them and test both senders on that base.
- 2026-12-24T12:37Z The 15 T1444 cases matched the starting branch exactly. With the sender capability separated, all 13 questions now advertise only Keep for the current service. The same callbacks returned the same results, including refusal on Delete, with identical service calls. The other two cases still had no question.
  - The capable fake retains both choices with a missing or zero size. The first two-suite run passed all 48 checks. I am rechecking after moving the capability next to each sender name.
- 2026-12-24T12:37Z Final strict Files types passed. All 48 targeted checks passed with zero skips, including an unavailable List and matching running and stopped inventory for both senders. Delete against the keep-only service refuses and closes without sending. No-choice stays unconfirmed, and the service still guards delivery independently.
- 2026-12-24T12:37Z checked: Compare the actual sender with a capable fake, including missing and zero sizes, running apps and an unavailable list.
- 2026-12-24T12:37Z checked: Keep confirmation explicit and keep the current service from advertising an unsupported operation. Report any decision that needs the owner before making it.
- 2026-12-24T12:38Z Signed local work branch kit/t1446-files-removal-capability at 54f07c753 on 080c3257c. The SSH signature matches the commit contents. Git lacks a configured signer list for identity verification. No push, workflow, OS operation or visual change.
- 2026-12-24T12:38Z blocked: Signed controller change and offline replay ready for Apps review. T770 remains open.
- 2026-12-24T12:39Z I verified the signature against the configured signing key and read the controller, both sender checks and the new tests at 54f07c753. Strict types and all 48 tests passed again. In fifteen replays the thirteen questions changed only whether deletion was offered. All calls and outcomes matched the previous reading.
- 2026-12-24T12:43Z unblocked
- 2026-12-24T12:43Z I will check the reviewed change on the branch that follows T1435. It can run independently without interrupting the parent run. Compare with main only after the Open and thumbnail changes.
- 2026-12-24T12:43Z Pushed the reviewed revision 54f07c753 at 12:43 UTC. The wait ends at 13:43 UTC.
- 2026-12-24T12:43Z blocked: Run 51587480401 started at 12:43:21 UTC on 54f07c753. Both Linux checks and a comparison on main after T1435 are pending. Check by 13:43 UTC.
- 2026-12-24T13:02Z Run 51587480401 on 54f07c753 passed 866 app tests on arm64 including 657 in Files. Matched all 130 added cases individually. Two checks require a system with no helper. Waiting for the two window checks and x86_64 units.
- 2026-12-24T13:05Z blocked: Run 51587480401 passed arm64 including 65 Files cases and three correct first frames. The workflow skipped x86_64 for this change. Started both targets explicitly in 51590958459 on the same 54f07c753. Check by 14:04 UTC.
- 2026-12-24T13:25Z On the explicit two-target run 51590958459, arm64 passed all 866 applicable app tests and 65 Files cases. Three first frames each showed the correct 20 rows. The second architecture started after arm64.
- 2026-12-26T12:08Z Checked 51590958459 on 54f07c753. Both Linux targets passed 866 app tests with two skips and all 65 Files checks. Each reopening showed 20 correct rows on the first draw, three times. T1624 repeats these after the row change.
- 2026-12-26T12:08Z blocked: Waiting for the combined check of the same sources in T1624.
- 2026-12-26T13:21Z Both targets passed the sender and removal cases on e9c5898f6 in run 51946648963. The landed tree in 0fbfabbdb matches. The current sender can only keep data. T770 and T1331 track the remaining platform work.
- 2026-12-26T13:21Z done

## Result

Files now distinguishes a sender that can remove data from one that can only keep it. A missing size never grants this ability. Landed in 0fbfabbdb.
