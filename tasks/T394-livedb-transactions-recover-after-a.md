---
id: T394
title: LiveDb transactions recover after a failed begin and distinguish a failed refresh from a failed write
status: done
owner: live-query agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:05Z
parent: T392
---

## Goal

A persistent app needs to know whether an edit committed before it offers to retry. Source review of LiveDb.transaction found two cases to check.

- If BEGIN IMMEDIATE throws, depth was already incremented. The next transaction can take the nested path without starting a transaction.
- If a subscribed read throws in publish after COMMIT, the catch tries to roll back a completed transaction. A caller could retry an edit already saved.

A small test can fail the first begin, then write and throw in the next transaction. Separately, make a subscribed read fail on refresh after a successful write.

## Done when

- [x] The next transaction after a failed begin rolls back cleanly on error and later edits publish normally.
- [x] A failed refresh after commit leaves a single saved change and no rollback attempt, with a clear result for the caller.

## Log

- 2026-12-22T03:32Z assigned: live-query agent
- 2026-12-22T03:32Z started
- 2026-12-22T03:32Z Read against the source by the coordinator: both cases confirmed. The depth is counted up before BEGIN is tried, so a failed begin leaves the next transaction on the nested path with no transaction open; and the refresh runs inside the same try as the commit, so a read that fails after the commit ends in a rollback of a transaction that is already closed. Given to an agent with T393; this one first.
- 2026-12-22T03:36Z Branch kit/t394-live-query from origin/main. Plan: tests first in kit/packages/live-query/test/live.test.mjs (compiled with esbuild like canvas's fake.test.mjs, hooks drawn with react-test-renderer), wired into npm test by a test script in the package; seen to fail on main's code on the remote machine; then the fix.
- 2026-12-22T03:46Z Tests seen to fail on main's code (remote machine, commit c1e646e0):
  - a transaction after a failed begin: the next transaction's write stayed after its error (1 row, expected 0), since it ran on the nested path with no transaction open.
  - a refresh that fails after the commit: the caller got "cannot rollback - no transaction is active" for a saved write, and the same through the hook.
  - a failure at the commit (a deferred foreign key) rolls back and throws: passes on main too, kept as a guard.
- 2026-12-22T03:49Z Fix on the branch (03568e36, tests 3bc73ac0). On the remote machine: typecheck clean; live-query 17 of 17 pass; canvas 16, react 8 and the Tasks app's 45 unit tests pass with it.
- 2026-12-22T03:55Z Pushed ee52e0f0; the kit workflow started by hand (the path filter saw only Markdown against the previous push).
- 2026-12-22T03:55Z checked: The next transaction after a failed begin rolls back cleanly on error and later edits publish normally.
- 2026-12-22T03:55Z checked: A failed refresh after commit leaves a single saved change and no rollback attempt, with a clear result for the caller.
- 2026-12-22T03:56Z Merged main into the branch (b4cbdcfd; the parts list and shard 3 now hold both pseudo-entries and live-query). Run 50967422303 of the kit workflow started on it; the hand-started run before it is cancelled by this push.
- 2026-12-22T04:19Z Run 50967422303: every arm64 job green but unit-pictures, where the controller rule failed on the new test app (two controllers in one file). Fixed (28ac4130: useItems.ts, useItemCount.ts); on the remote machine the whole npm test, the typecheck and the live-query part pass. A new kit run started by hand on 28ac4130.
- 2026-12-22T04:40Z Run 50970907845 of the kit workflow on 28ac4130: green on every arm64 job (x86_64 and macOS not needed by the change). In it: live-query's 17 unit tests in npm test, and the live-query part's 4 PASS in behaviour-3. The branch's head 679fae77 adds only the bench script, [skip ci]. Done on my side; for the coordinator to read and land.
- 2026-12-22T04:43Z Merged main again (613aabf6; conflicts in behaviour.sh, behaviour-shards, changes.md and ci.md, both sides kept: start-failures and live-query in shard 3). Shard check on the remote machine: PASS, 47 parts in 3 shards. Shard 3 stays the short one (jobs of run 50970907845: behaviour-1 12m42s, -2 11m03s, -3 10m00s). Full run 50974460153 started by hand.
- 2026-12-22T05:04Z Run 50974460153 of the kit workflow on 613aabf6 (main merged at that time): green on every arm64 job. Shard jobs: behaviour-1 12m32s, -2 10m52s, -3 10m49s. For the coordinator to land.
- 2026-12-22T05:05Z done

## Result

A transaction whose start fails no longer lets the next one keep a write it should have rolled back, and a refresh that fails after a saved write no longer reports the write as failed: the caller gets its value, the failing query gives its error to its own readers, and the others draw the write. Each fault had a test that failed on main first. On main at 2744505b.
