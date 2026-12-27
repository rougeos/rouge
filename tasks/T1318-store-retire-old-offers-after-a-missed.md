---
id: T1318
title: Store — Retire old offers after a missed first job reading
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

T1316 reproduced an available Install action for an app that was already installed. The inventory arrived during installation and the first successful Watch came after the last record of the job disappeared.

Check current local state before allowing that old offer to act. Handle the service reporting AlreadyInstalled even when an installation finishes immediately after a good reading. Keep ordinary starts and duplicate readings inexpensive. No new authority, persistent receipt, design or automatic network lookup.

## Done when

- [x] Prove the failure first. Cover a lost first Watch, a delayed first success beyond job retention, a clean start and an installation racing the press. Old controls cannot submit another change. Count the local reads and remote lookups.
- [x] Review the controller and tests, rerun the related Store checks, then read the results on both Linux targets and verify the change on main.

## Log

- 2026-12-24T07:41Z started
- 2026-12-24T07:42Z Using the clean Store at 5f69ad732 for the first-failure cases. The scratch test archive adds only the programming interface changes under kit/packages from 9b99af1b5 to 58dc1475c. The Store worktree keeps its existing Kit files.
- 2026-12-24T07:43Z All four new checks failed against the unmodified controllers. An initial dropped Watch and Busy lasting beyond retention both enabled a stale offer. With no page selected the inventory stayed current after the gap. AlreadyInstalled left the prior Install available after a healthy first Watch.
- 2026-12-24T07:46Z The expanded test-only patch failed six checks on the original code. The Store now counts interruptions separately from Kit’s unknown reading and uses the existing local refresh on a successful reconnect. AlreadyInstalled, OtherSource and InImage on Install all retain the refusal and invalidate the contradicted offer.
  - The first candidate passed all 98 Store checks, scoped types, controller structure and 21 prior comparison cases. The generated socket replay recovered the installed copy with one List and Access in both T1316 cases.
- 2026-12-24T07:47Z checked: Prove the failure first. Cover a lost first Watch, a delayed first success beyond job retention, a clean start and an installation racing the press. Old controls cannot submit another change. Count the local reads and remote lookups.
- 2026-12-24T07:47Z Review patch SHA-256 29cd59148eea30e1fe4964ac4bd6b6bc4b60ecab58642b9f42313a2e9e69e29b, three unstaged Store files on 5f69ad732. The final 98 Store checks, controller structure, scoped types, 21 previous comparisons and 19 generated socket cases passed. Replay under build/t1318.
  - Both missed jobs recovered through one local List and Access without another lookup or write. A late refusal left the other page’s offer usable. NotAllowed still permitted a fresh press. Checks took 0.94 to 1.35 seconds each including setup with no lock wait.
- 2026-12-24T07:47Z blocked: Awaiting Apps review and joint Kit verification on both Linux targets. No commit or push.
- 2026-12-24T07:47Z Reviewed and signed 7f2f63d35 on the Store work branch. I reproduced six failures before the fix. Reran 98 Store checks, 21 more cross-page cases and 19 socket simulations with generated data. Both restarts sent a single new List and Access without a second Look or Install.
- 2026-12-24T07:48Z blocked: Waiting for the Kit group with T1254 after OS T516. Read both Linux results and check landing on main.
- 2026-12-24T08:52Z blocked: Landed on main in 2d797efcf. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 2d797efcf. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Review the controller and tests, rerun the related Store checks, then read the results on both Linux targets and verify the change on main.
- 2026-12-24T09:09Z done

## Result

A missed initial Watch reading retires old offers and triggers a new local check in the Store. Landed in 2d797efcf.
