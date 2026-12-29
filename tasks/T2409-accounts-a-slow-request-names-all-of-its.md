---
id: T2409
title: Accounts: a slow request names all of its parts
status: done
owner: t1813-accounts
area: os
created: 2026-12-28
updated: 2026-12-29T00:02Z
parent: T1813
---

## Goal

When a request to the account service is slow, the journal says which of its steps took the time. In a sign-in of 5.2 s (run 52305888202, RT-GB) 2.5 s of it was only called "other".

The next slow request explains itself: every wait that can be long has a name in that line.

- A sign-in first: closing what was left over, reading the folder's header, opening the volume, the session's files, the notes.
- The limits stay as they are, and nothing is waited for in another way.

## Done when

- [x] In a slow sign-in on the image, what is still called other is under 0.3 s
- [x] A unit test holds the names of a sign-in's steps, and a wait inside another is counted once
- [x] Part GB of the accounts test prints the steps of its slowest sign-in

## Log

- 2026-12-28T15:53Z started
- 2026-12-28T15:53Z Read what run 52305888202 kept of its slow sign-in. The unnamed 2.5 s cannot be split further from it: the journal's line has three steps, and the report keeps only the longest.
  - By the journal's times about 2.2 s of it lie before the folder is mounted for its person, and at most 0.17 s after. So it is not the session's files or the notes.
  - Left without a name there: reading the folder's header, and opening the volume. Which of the two is not known.
  - The line also counts named steps as other from the fourth on. It will name each one that is long enough to matter.
- 2026-12-28T16:40Z Every part of a sign-in that can take long has its name now, and the journal's line names each step of 0.05 s or more. Other is only what has no name. Each part of the accounts test prints its slowest sign-in with its steps. Local, not read yet.
- 2026-12-28T16:59Z The root test on real file systems: a sign-in of 4.7 s in an unoptimized build, of it 0.001 s without a name. With one name taken out the test fails. The time that an image loses is not shown by this: that takes one image run.
- 2026-12-28T17:02Z Read and approved: each part of a sign-in that can take long has its name in the log. It goes along with T2341's push, after the twentieth.
- 2026-12-28T18:42Z Ready, and waits for one thing: tonight's landing on main (its full run ends at about 19:20Z). This piece is merged onto that and gets its own run then.
- 2026-12-28T19:41Z Goes along in T2341's push d2a9fcea5, run 52370949492. That run shows where a slow sign-in on an image spends its time.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:56Z Measured on two image runs: the slowest sign-in is the one of part GB, 3.6 s and 3.4 s. Opening the key slot takes 1.65 s of it.
  - The rest changes from run to run: reading the folder's header, planning its space, committing, opening the volume. What has no name is 0.01 s.
- 2026-12-28T20:56Z checked: In a slow sign-in on the image, what is still called other is under 0.3 s
- 2026-12-28T20:56Z checked: A unit test holds the names of a sign-in's steps, and a wait inside another is counted once
- 2026-12-28T20:56Z checked: Part GB of the accounts test prints the steps of its slowest sign-in
- 2026-12-28T22:36Z Finished. It lands with the twenty-second joint branch (whole run 52393649404), and is closed then. Nobody works on it until then.
- 2026-12-29T00:02Z done

## Result

On main (463cddb27f, full run 52404729987). A slow sign-in names all of its parts in the service's log.
