---
id: T1027
title: Files — Keep the same proposed destination across transfer windows
status: done
owner: t1027-shared-proposal
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T797
---

## Goal

T1024 found that two views can offer different names for a single conflict. A displayed escape can also be mistaken for the actual filename. Keep the exact proposed destination with the conflict while it is visible. Separate its display text from the name passed to the filesystem.

Use the shared queue and transfer readings. Leave the choice of how to suggest a name and the T797 design separate.

## Done when

- [x] Two views see one current proposal. Accept it at most once using the exact name shown. An answer to a withdrawn proposal or earlier conflict cannot dispatch a job. An occupied destination asks again without silently changing names.
- [x] Exercise both operations, a non-text name and its literal lookalike, changing a proposal, moving between views, cancellation, stale answers and cleanup. Keep attempts and source names intact and review both Linux results before landing.

## Log

- 2026-12-23T20:33Z started
- 2026-12-23T20:33Z assigned: t1027-shared-proposal
- 2026-12-23T20:34Z The current queue checks the attempt and result, but accepts a separate target argument at confirmation. A changed proposal needs its own identity.
  - The queue will share one frozen choice across views and check that identity on both updates and confirmations. Keep cancellation tied to the attempt. No T797 or naming policy changes.
- 2026-12-23T20:36Z Queue confirmation now accepts only the frozen choice from the shown conflict. An older choice cannot publish another key. Separate views keep their editable fields and share the same immutable choice.
  - The initial migration passed 98 focused tests, scoped typecheck and controller structure on Linux arm64. Added cases for A to B to A, withdrawal, cancellation, regrouping and a competing writer.
- 2026-12-23T20:37Z 103 focused checks passed on local Linux arm64 with no skips, plus the Files typecheck and controller structure. Native copy and move kept the original and a competitor intact, asked again on the second attempt and used the exact FF byte on the third.
  - The T1020 rate counts were identical with one and eight views. The frozen choice survived regrouping, ignored retired answers and delayed updates, and disappeared on cancel, dismissal or a new attempt.
  - Review evidence is in build/t1027/shared.patch and final.log. The existing local module predates T847. Both workflow architectures remain for review before landing.
- 2026-12-23T20:37Z checked: Two views see one current proposal. Accept it at most once using the exact name shown. An answer to a withdrawn proposal or earlier conflict cannot dispatch a job. An occupied destination asks again without silently changing names.
- 2026-12-23T20:37Z blocked: Waiting for Apps review before signing, then the joint Linux checks on both architectures before landing.
- 2026-12-23T20:38Z unblocked
- 2026-12-23T20:38Z Signed local commit 1879c6ef7 on kit/t1027-shared-proposal after Apps review. Verified the signature, parent 7329f4630, clean worktree and unchanged four-file diff 8ee823fa6595 before and after signing.
  - The tested files match the 103 passing arm64 checks, typecheck and controller structure. No push or workflow.
- 2026-12-23T20:38Z blocked: Waiting for joint Linux checks and Apps review of both architectures before landing.
- 2026-12-23T20:38Z Reviewed the four-file diff 8ee823fa6595 and verified the signature and tested sources. The competing writer kept the literal name while the confirmed byte name went to the correct operation. Sent 1879c6ef7 to Kit for joint verification after T1020.
- 2026-12-23T20:40Z Kit accepted 1879c6ef7 for the fifth combined branch. Review the integrated source and the two Linux results when available.
- 2026-12-23T20:43Z Verified that the four files in Kit’s combined branch at 73bbad63d match the tested version at 1879c6ef7. Both Linux results are still needed.
- 2026-12-23T23:18Z On main in 9aa321d5d. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Exercise both operations, a non-text name and its literal lookalike, changing a proposal, moving between views, cancellation, stale answers and cleanup. Keep attempts and source names intact and review both Linux results before landing.
- 2026-12-23T23:18Z done

## Result

Keep Both uses the same proposed name across transfer views and ignores withdrawn answers. It keeps the original source name distinct from the attempted destination.
