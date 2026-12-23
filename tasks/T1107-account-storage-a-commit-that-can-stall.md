---
id: T1107
title: Account storage: a commit that can stall for 30 seconds and refuse a sign-in
status: in-progress
owner: t617 agent
area: os
created: 2026-12-23
updated: 2026-12-23T23:40Z
parent: T617
---

## Goal

The account service never waits half a minute for a commit of the partition.

Its commit asks btrfs's own thread to do the work. When another commit comes at the same moment the request can be lost, and the caller waits for that thread's next regular round, 30 s later. The service holds the lock on the space meanwhile, so an account's creation or a sign-in gives up with Busy.

On main since 2026-12-16. Seen in a raced trial, 2 of 81 commits; it is the likely cause of a red accounts run on 2026-12-23.

## Done when

- [ ] The raced trial that showed the stall shows none, over at least as many commits
- [ ] A sign-in and a creation during such a commit succeed
- [ ] The accounts tests pass on the image

## Log

- 2026-12-23T23:28Z started
- 2026-12-23T23:28Z Started. Worktree on base/commit-stall from main at 54f3f3153. First the forms of the commit are compared in the raced trial, then a check that fails on main's, then the repair
- 2026-12-23T23:31Z The cause, read in the kernel's source (fs/btrfs: transaction_kthread, btrfs_commit_transaction_async): START_SYNC sets a flag and wakes btrfs's own thread. While that thread is still writing the commit before, the wake does nothing, and it then sleeps up to 30 s without looking at the flag again
  - START_SYNC returns the transaction's id only once the commit has begun, so waiting on that id cannot help: the first call is what waits
  - Being tried in the raced trial: asking again from another thread, and a commit in the caller's own context
- 2026-12-23T23:40Z The raced trial, on a scratch disk. The loss needs no luck: a commit asked for right after another one had begun took 30.6 s, 3 of 3 times, with main's form
  - Asked again from another thread after 0.2 s, 0.4 s and so on: 32 of 32 were not heard at first, the longest took 1.0 s. In the random race 427 commits, 19 not heard at first, the longest 0.6 s
  - The other candidate commits in the caller's own context, by writing the file system's label again as it is: 87 commits, none lost, the longest 0.85 s. It may write at rest too; being measured
