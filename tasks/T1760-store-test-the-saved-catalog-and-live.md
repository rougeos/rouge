---
id: T1760
title: Store — Test saved search and live inventory with the new Kit reader
status: done
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:06Z
parent: T1728
---

## Goal

Bring T1727 and T1728 onto the landed Store code from T1652. Test against the Kit reader in the second joint OS build for T1707 before the branch lands. Use a private copy and preserve the earlier controls.

Prove that a saved listing from a retired source cannot still be used. Keep the catalog parser and T508 design separate.

## Done when

- [x] Produce a reviewable Store-only change against main and check the matching public reader. Cover the late source and open-build observations together.
- [x] Compare old and new behavior using repeatable tests. Record the exact inputs, any remaining Linux checks and what must still be true before landing.

## Log

- 2026-12-26T19:24Z reworded the title; it was: Store — Test the saved catalog and live inventory together with the release candidate reader
- 2026-12-26T19:25Z started
- 2026-12-26T19:26Z Checked the landed Store tree against 4995895dc. T1652 already includes the Watch fixture correction that had to be added separately in the first trial.
  - In 566507e5a the Kit packages differ from this checkout only in the public Apps reader, the example and its tests. Using all three from the same revision with its interface and recorded answers.
- 2026-12-26T19:27Z The Kit reader passed all 21 checks. The landed Store passed 151 of 152, with the old Watch expectation missing sourcesMark. This same failure remained after combining the two patches, alongside four expected failures when testing without the T1728 implementation.
  - Using exactly the one-line Store snapshot expectation from the OS branch. The older branch’s appAccess tests must not replace the 212 lines of landed T1652 coverage.
- 2026-12-26T19:28Z Reviewing the earlier reader against the T1707 service. If one source can no longer be read, an established Watch can lose its aggregate mark. Check that the reader asks for a fresh List once and keeps only independently identified sources, including after a reconnect.
  - Kit has room after the thirty-first build and T1707 land. Test the two upstream changes together privately first.
- 2026-12-26T19:30Z After taking the upstream Store assertion, 152 original and 155 with the saved index passed. Adding the four watch checks without T1728 gave exactly four failures. The combined patches passed 159. The same 159 passed in a private three-file simulation with Kit ca50fe0a4 and serviceRead.ts.
  - A new control exposed a further problem in both combinations. When the source mark went from known to missing with the service still connected, no local List checked which sources were still valid. A disconnect and reconnect did refresh. Testing a bounded fix that also covers a late initial List.
- 2026-12-26T19:32Z A loss of the aggregate source mark now prompts one local List, including when the first reply was delayed. An unanswered first Watch, repeated missing values and actual disconnect remain distinct.
  - With both Kit readers, two of the three added controls failed without the fix. With it, each passed 162 Store cases, 21 public reader cases, strict types and all eight Store controller checks. The independent source survived, and the retired icon released once.
  - The earlier note on appAccess line count meant the T1652 coverage as a whole. The candidate preserves every original line of the landed test and appends the new cases.
- 2026-12-26T19:33Z checked: Produce a reviewable Store-only change against main and check the matching public reader. Cover the late source and open-build observations together.
- 2026-12-26T19:33Z The two mounted readers agreed with the matcher on 395 saved catalog pages across two languages. For each language, 48 changed searches ran 48 queries. Another 32 unchanged renders ran none.
  - Private patch and replay under build/t1760. The three upstream files combined cleanly in the simulation, including the shared decoder. The real merge and both Linux checks still belong to Kit and OS. T1761 covers the installed service.
- 2026-12-26T19:33Z checked: Compare old and new behavior using repeatable tests. Record the exact inputs, any remaining Linux checks and what must still be true before landing.
- 2026-12-26T19:36Z Coordinator reproduced both failures without the correction. The first List finished after the source mark was lost, and an open page could still accept a selection. The correction passed all 162 Store tests and 21 reader tests in each combination, plus strict types and eight controller checks.
  - Kit has offered the next shared build once T1707 and build 31 are on main. Only the root dependency lock changes outside the Store. The upstream snapshot assertion stays with T1707.
- 2026-12-26T19:36Z blocked: Awaiting OS T1707 and Kit build 31 on main. Recheck the combined patch there and send Kit one branch for the next build.
- 2026-12-26T20:03Z Compared the latest joint OS (c843411a5) and Kit (55a059862) branches against the local trial inputs. Neither changed the Store or its Kit reader. The desktop and image checks remain in progress. T1766 must also verify catalog origin before a new import supplies visible results.
- 2026-12-26T20:26Z Kit build 31 is on main in 186cef199. The OS T1707 source fields and corresponding Store snapshot are still missing. Start the combined branch after they land and use a fresh install from the updated lock file.
- 2026-12-26T20:27Z blocked: OS T1707 still needs to land on main. Recheck the Store patch there with the new lock file and send Kit one branch for Linux verification.
- 2026-12-26T20:40Z unblocked: OS T1707 landed in 0fac40097 alongside the Kit 31 reader. Recheck the combined change in an isolated worktree on that commit, with dependencies from the new lock file.
- 2026-12-26T20:40Z Verified the reviewed patch digest and the merged base 0fac40097. Preparing only the Store and its dependency entry on that revision. The earlier test snapshot adjustment is already on main.
- 2026-12-26T20:42Z Fresh offline npm ci on 0fac40097 installed 71 packages. The first cache lacked Vite. A private copy of Kit’s existing cache supplied the complete set. All 33 workspaces matched the lock and LiveDb resolved to this worktree.
- 2026-12-26T20:42Z Signed local df5f52d67 on 0fac40097. Its tree matches an independent application of the reviewed patch alone. The landed snapshot was unchanged.
  - Strict Store types, eight controller checks, all 21 Kit reader tests and 162 Store tests passed. The reference matcher agreed on all 395 saved pages across two languages. Per language 48 changed searches ran 48 queries and 32 identical renders ran none.
  - Local Mac checks only. Kit handles both Linux targets. The catalog supplier check remains separate in T1766.
- 2026-12-26T20:43Z An independent case failed at df5f52d67. The initial List had a source mark. The first Watch reported it as unknown. Both rows remained selectable before and after rendering, and the Store made zero local checks.
  - Asked for a correction on the same branch. Distinguish the first actual Watch reply from waiting for one. Check unaffected sources and the number of rereads as well as the old press.
- 2026-12-26T20:43Z The coordinator’s first-reply case reproduced on df5f52d67. With a marked List already displayed, a first Watch reply saying not-known produced no new local read. A press still selected the old row before React ran and after it rendered. The first explicit reply needs to be distinguished from waiting.
- 2026-12-26T20:44Z Both new regressions failed before the correction. After it, the first not-known result retired the press synchronously and prompted exactly one List in both delivery orders. Both independent reproductions passed. Rechecking that two unknown marks keep individually proven entries usable.
- 2026-12-26T20:45Z Signed 762f11d3a locally over df5f52d67. All 164 Store and 21 Kit reader checks, eight controller checks, strict Store types and 395 page comparisons passed.
  - Both unknown readings kept the independently proven row selectable with no extra List. An already checked missing mark, a delayed List and a reconnect all remained bounded. Pending coordinator and Linux review.
- 2026-12-26T20:45Z Verified both signatures, the scope of the eight files and the single dependency entry. At 762f11d3a the original failing press was refused in the same turn. Exactly one local List ran, and the independent source returned.
  - My repeat passed 164 Store and 21 Kit reader tests, strict types, eight controller checks and 395 page comparisons. Sent df5f52d67 and 762f11d3a together to Kit for build 32.
- 2026-12-26T20:45Z blocked: Waiting for Kit to verify both Linux targets and land the two reviewed commits. New imports still require T1765 and T1766.
- 2026-12-26T20:48Z Kit accepted both changes for build 32. Compared the saved reader at cd79d1cb4 and the first Watch correction at 97a052ea8 with the reviewed branch. All Store files and the dependency lock match. Verified both signatures.
  - Kit reports a clean install, types and plain tests passing. The test commit 1e7f1ae9c has the same tree. Both Linux results using the built module are pending.
- 2026-12-26T20:48Z Both Kit jobs started on the checked tree at 1e7f1ae9c. Run 52006506299 covers arm64 and 52006511815 covers x86_64. Each includes Files T1770.
- 2026-12-26T20:59Z I checked both Linux summaries for 1e7f1ae9c, arm64 52006506299 and x86_64 52006511815. On each, all 164 Store and 58 live query tests passed. Of 141 system tests, 140 passed and one needed a user service manager. No failures.
  - The Store and lock file match 762f11d3a. The full tree matches the Kit 32 candidate 97a052ea8.
- 2026-12-26T20:59Z blocked: Waiting for Kit to land build 32. New catalog imports are separate in T1765 and T1766.
- 2026-12-26T21:06Z unblocked: Kit 32 landed on main. I verified the signatures of e3cdce65a and 29a9b5617. Apps, Kit, the compositor and both package manifests match the Linux test tree at 1e7f1ae9c.
- 2026-12-26T21:06Z done

## Result

The combined reader landed in e3cdce65a and 29a9b5617. Both Linux runs passed all 164 Store tests. The saved page and the live selection use the same current source information. Catalog import remains separate in T1765 and T1766.
