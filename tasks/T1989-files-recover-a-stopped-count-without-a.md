---
id: T1989
title: Files — Recover a stopped count without a second summary write
status: done
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:07Z
parent: T1985
---

## Goal

In T1985 the folder could still say Stopping after all the file answers arrived. Try deriving the result from saved answers and confirmation that folder traversal ended.

Use generated records in the private trial. Keep the production schema, engine and design unchanged.

## Done when

- [x] Compare a crash on each side of the final answer and the end of the walk. Check an empty folder and a failed acknowledgment. Preserve every saved answer.
- [x] Repeat the comparison and report when a stopped count is justified and what remains uncertain.

## Log

- 2026-12-27T07:03Z started: Testing the order of Stop, the last saved file answer and a simulated acknowledgment that traversal ended. Each interruption will use a fresh process for the read.
- 2026-12-27T07:04Z I am testing a read that joins the folder attempt to saved file answers and checks traversal separately. The first local preflight stopped at memory pressure level 2 before Node started. Preparing the generated cases while it clears.
- 2026-12-27T07:05Z After pressure returned to normal, all 20 generated cases passed in about 4.5 seconds. Each reopened in a fresh process with read-only queries and no updates.
  - When the final answer and the matching acknowledgment both committed, either order yielded two confirmed and stopped. Before acknowledgment, two saved successes stayed intact but the walk remained unconfirmed.
  - Refusing the acknowledgment before or after the answer preserved both successes. Refusing the child answer left one confirmed and one unresolved. An empty record needed Stop and the acknowledgment to yield stopped at zero.
- 2026-12-27T07:06Z checked: Compare a crash on each side of the final answer and the end of the walk. Check an empty folder and a failed acknowledgment. Preserve every saved answer.
- 2026-12-27T07:07Z A stale acknowledgment did not settle the walk. An old answer could not settle a retry. The generated independent job stayed out of the count. Both subscriptions and a separate connection agreed.
  - The private replay and notes are under build/t1989. The independent replay matched all observations. Node ran the journal directly with one constructor property expanded in a scratch copy of LiveDb.
  - Traversal and file answers were simulated. The next check is whether a real walk can still change the destination through a delayed callback when it signals that it has stopped.
- 2026-12-27T07:07Z I repeated the 20 generated cases in fresh processes and checked the read-only results against the saved answers. All six settled examples had closed admission, an acknowledgment from the matching walk and no unresolved file. Rejecting the acknowledgment preserved both file answers.
  - The journal cannot establish by itself that the walk is over. Next hold a callback from a real traversal and check whether it can still alter the destination after the proposed acknowledgment.
- 2026-12-27T07:07Z checked: Repeat the comparison and report when a stopped count is justified and what remains uncertain.
- 2026-12-27T07:07Z done

## Result

The comparison recovered a stopped count in either commit order without writing a summary. A missing traversal acknowledgment or unresolved file kept the result uncertain. The private model simulated traversal and file answers. No production change.
