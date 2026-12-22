---
id: D162
title: The GitHub organization is on the Team plan, with a 50 GB build cache
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D401]
refines: [D105]
specs:
  - specs/06-build-pipeline.md
---

# D162: The GitHub organization is on the Team plan, with a 50 GB build cache

The `rougeos` organization moved from GitHub's Free plan to Team, and the repository's Actions cache limit was raised from 10 GB to 50 GB. Builds still run on GitHub's standard runners, whose minutes are free for a public repository.

**Status:** decided and done on 2026-12-17 by the owner ("I've upgraded the org to team."; "I've set it to 50GB."). The coordinator confirmed both through GitHub's API the same day.

## Context

Two limits were measured that day, after the owner asked coordinators to find what slows the work.

- **Jobs at once.** The Free plan allows 20 jobs at a time across the organization. At 05:48 UTC, 20 were running and one was waiting: four OS builds, a reproducibility build, a kernel build and the app framework's new checks. Work in progress to shorten an OS build from 90 to about 50 minutes does it by running more jobs side by side, which would have hit the limit harder.
- **Cache.** A repository gets 10 GB of Actions cache; least recently used entries are evicted beyond it. The OS builds used 8.6 to 9.4 GB (two 1.8 GB entries for freedesktop-sdk that every build restores, and 200 to 240 MB per branch build of our own elements, [D105](D105-github-cache-for-our-elements.md)), leaving nothing for the app framework's builds.

## Options considered

1. **The Team plan**: 60 jobs at once; eligible to raise the cache above 10 GB at 0.07 dollars per GB per month for what is used above 10 GB. Priced per member; the organization has one. The owner's figure was 48 dollars a year.
2. **A third-party runner service** (the owner asked about Blacksmith). It charges per minute, public repository or not; at December's usage (about 35,000 minutes in 17 days) the coordinator estimated 250 to 500 dollars a month from rates it could not confirm on the vendor's own page. It buys speed, not savings.
3. **Storing caches in GitHub's container registry**, free for public packages for now: engineering spent on a workaround that GitHub may start billing with a month's notice.
4. **Our own build machine as a runner**, with its own disk as cache: no limit on jobs or cache. The owner has said a dedicated build machine is coming; it is not here yet.
5. **Stay as it was** and accept slower builds.

## Decision and reasons

Option 1, by the owner, after confirming that minutes stay free and unlimited on the public repository and that the plan gives 60 jobs at once. It lifts both limits the same day for a few dollars a month, with no engineering. Option 4 remains the plan for when the build machine arrives ([Q40](../specs/open-questions.md)).

## Costs and consequences accepted

- The plan's price, and up to about 2.80 dollars a month for cache if all 50 GB were used.
- The organization now has a payment method. Usage beyond the free allowances on its two private repositories is billed where it used to be blocked; a budget in the billing settings caps it. The public repository is not affected.
- Cache entries unused for 7 days are still deleted (the retention setting was left at its default).
- Not checked: the 60-job limit under a real load.

## What happened next (2026-12-17, evening)

The 50 GB limit had no effect on its own. Only the first 10 GB of cache are free, and the organization's spending budget did not allow paid use, so when the cache reached 10 GB GitHub made all of it read-only: every save failed with the warning "Cache reservation failed: You have reached your configured budget, your cache is now read only to prevent additional charges", and for about 16 hours runs rebuilt what they should have restored. The coordinator found it while looking for why builds were slow, deleted 28 stale entries to bring the cache back under 10 GB, and told the owner. The owner then raised the budget: "I've updated the budget to be $40." Whether a save now succeeds above 10 GB is to be confirmed in a run. The workflows are being changed to delete old entries themselves and to report a refused save (board task T084).

**Seen to work (2026-12-18, 00:03 UTC).** With the budget at 40 dollars, a run on `main` saved a 2.8 GB entry while 11 GB were already stored, and the entries added up to 13.9 GB afterwards. The cache is no longer read-only above 10 GB.

## Links

- Refines [D105](D105-github-cache-for-our-elements.md). Earlier: [D020](D020-public-build-caches.md).
- The question as asked: task T068.
