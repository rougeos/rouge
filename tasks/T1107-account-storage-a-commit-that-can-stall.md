---
id: T1107
title: Account storage: a commit that can stall for 30 seconds and refuse a sign-in
status: done
owner: t617 agent
area: os
created: 2026-12-23
updated: 2026-12-24T02:11Z
parent: T617
---

## Goal

The account service never waits half a minute for a commit of the partition.

Its commit asks btrfs's own thread to do the work. When another commit comes at the same moment the request can be lost, and the caller waits for that thread's next regular round, 30 s later. The service holds the lock on the space meanwhile, so an account's creation or a sign-in gives up with Busy.

On main since 2026-12-16. Seen in a raced trial, 2 of 81 commits; it is the likely cause of a red accounts run on 2026-12-23.

## Done when

- [x] The raced trial that showed the stall shows none, over at least as many commits
- [x] A sign-in and a creation during such a commit succeed
- [x] The accounts tests pass on the image

## Log

- 2026-12-23T23:28Z started
- 2026-12-23T23:28Z Started. Worktree on base/commit-stall from main at 54f3f3153. First the forms of the commit are compared in the raced trial, then a check that fails on main's, then the repair
- 2026-12-23T23:31Z The cause, read in the kernel's source (fs/btrfs: transaction_kthread, btrfs_commit_transaction_async): START_SYNC sets a flag and wakes btrfs's own thread. While that thread is still writing the commit before, the wake does nothing, and it then sleeps up to 30 s without looking at the flag again
  - START_SYNC returns the transaction's id only once the commit has begun, so waiting on that id cannot help: the first call is what waits
  - Being tried in the raced trial: asking again from another thread, and a commit in the caller's own context
- 2026-12-23T23:40Z The raced trial, on a scratch disk. The loss needs no luck: a commit asked for right after another one had begun took 30.6 s, 3 of 3 times, with main's form
  - Asked again from another thread after 0.2 s, 0.4 s and so on: 32 of 32 were not heard at first, the longest took 1.0 s. In the random race 427 commits, 19 not heard at first, the longest 0.6 s
  - The other candidate commits in the caller's own context, by writing the file system's label again as it is: 87 commits, none lost, the longest 0.85 s. It may write at rest too; being measured
- 2026-12-23T23:49Z The two repairs compared at rest, which decides it: the commit in the caller's own context writes 104 KiB each time where nothing has changed, about 1.7 GiB a day at one every 5 s. Asking btrfs's own thread writes nothing then
  - So the request is made again from another thread. Longer trial: 1648 raced commits, 19 not heard at first, the longest 1.3 s; one of them needed a third request, so a single second one would not do
  - The two new checks fail on main's form (a commit 30.5 s; an account made in 34 s and signed in to after 59 s) and pass on the repair (50 of 50 commits not heard at first, all asked again; made in 3.3 s, signed in after 3.5 s)
- 2026-12-23T23:50Z Pushed alone: base/commit-stall at ef8640618 (the repair da94018b7, then the trigger line), run 51467197016 with [accounts]. The unit suite had no build slot on the Mac; the image's build runs it
  - For the reading: every request ends when its commit begins or fails, and the function waits for all of them. A request that left in the moment the commit began can meet the next transaction and is then made heard too; how often that happens is being counted
- 2026-12-23T23:57Z A slow disk (150 ms for each write) shows why asking once more is not enough: with a single second request 3 of 4 commits still took 31 s. The second one came while the commit before was still being written. The request is repeated until the commit begins
- 2026-12-24T00:08Z The repair on the slow disk: 48 of 48 commits not heard at first, up to four requests each, the longest 2.7 s
  - Requests made after the commit had begun, counted over 1814 raced commits: 1. It met the next transaction and was made heard, so it cost one commit more
- 2026-12-24T00:56Z The coordinator read the repair and accepts its form. The first outside reading is in, checked against the kernel's source: two changes before the full run.
  - The wait between two requests gets an end: at most 1 s. It doubled without end, which on a very slow disk could itself have become a long wait.
  - The test counts the requests that were made, and not the time a commit took.
- 2026-12-24T01:09Z Run 51467197016 is green, 9 of 9 jobs; the image's build ran 120 unit tests
  - From the outside readings: before each further request the caller now waits for the commit under way (WAIT_SYNC with the id 0), and its own commit is waited for before any request that is left is seen to. Compared once with a plain cap of 1 s between requests
  - Slow disk (150 ms for each write): the longest wait 2.3 s against 14.1 s, 2 requests for a commit at most against 10
  - Random race: 1318 commits, the longest 0.5 s, none too many; the cap: 420 commits, 3.6 s, 2 too many. So this form is taken
  - The two checks count the further requests now, and the second one shows that a pass had to ask again while it held the space lock
- 2026-12-24T01:17Z Pushed for the full run: base/commit-stall at 652649976 (57e7e356d, then main merged in), base run 51480867023, no job named
  - The two checks on main's form: a commit 30.6 s; signed in after 47.5 s. On this form: 50 of 50 commits asked for again, the longest 0.7 s; signed in after 2.2 and 2.4 s, and 14.1 s once while the Mac was busy, with 9 to 19 further requests made by the passes beside it
  - The second check's limit is 30 s and not 20 s: one lost request takes longer than that by itself, and a busy disk does not
- 2026-12-24T02:07Z Full run 51480867023 on 652649976: green, every job. Accounts: 82 entries, 80 pass and 2 only recorded (O27, F8), as on main; F16 is new and came with main (T756). Integrity and updates: no fail and none unjudged
  - Times against main's run 51463178689: O 32.1 min for 32.0, short-1 21.8 for 21.5, short-2 20.9 for 20.2, short-3 19.7 for 20.1, CT 12.1 for 13.1. A sign-in's median 1.39 s for 1.31, a sign-out's 0.17 s for 0.14; three runs of main lie between 1.26 and 1.88, and 0.14 and 0.17
  - Ready to land
- 2026-12-24T02:10Z Landed on main at 553c2c044, with spec 26's text. The hosted runs of the two root tests come with T617's full run, base/full-mark.
- 2026-12-24T02:11Z checked: The raced trial that showed the stall shows none, over at least as many commits
- 2026-12-24T02:11Z checked: A sign-in and a creation during such a commit succeed
- 2026-12-24T02:11Z checked: The accounts tests pass on the image
- 2026-12-24T02:11Z done
