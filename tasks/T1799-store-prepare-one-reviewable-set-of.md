---
id: T1799
title: Store — Prepare one reviewable set of catalog changes for integration
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:39Z
parent: T1766
---

## Goal

T1798 combines changes from several private trials. Integration after OS T1765 needs a reviewable Store change and focused checks that will run from the normal app test suite. Avoid depending on the order of those private trials.

Prepare the comparison in a private archive using the published reader and update change. Keep production integration under T1766.

## Done when

- [x] Consolidate the Store changes and a compact set of meaningful regression tests. Verify an independently applied change against the agreed reader with clean dependencies. No product change to Kit, OS or the shared checkout.
- [x] Show that the tests catch the stale listing, repeat refresh, disputed Install and misleading source confirmation. Give a short replay, file list and any limits. Leave the shared Linux and installed checks to T1766.

## Log

- 2026-12-26T21:31Z started
- 2026-12-26T21:33Z Isolated the eight Store files over main 4504da48f and T1789 12c334088. The public Kit T1765 reader and saved answers from ea024debf match the reviewed input. Adding shared-window cases to the regular Store suite so replay can apply one Store patch.
- 2026-12-26T21:34Z The four new Store cases pass together in the regular suite after a clean offline install. One fixture mounts a direct reader and a SQLite reader with independent List replies, a single Watch and one shared refresh owner. The earlier-started List can contradict the later one after an Install offer or a completed job.
- 2026-12-26T21:35Z Four independently weakened copies failed the intended assertions. They exposed the disputed listing, issued two Refresh calls instead of one, sent one Install after conflict, or called both copies verified when the source was unknown. The baseline retains 169 passing Store checks.
- 2026-12-26T21:37Z checked: Consolidate the Store changes and a compact set of meaningful regression tests. Verify an independently applied change against the agreed reader with clean dependencies. No product change to Kit, OS or the shared checkout.
- 2026-12-26T21:37Z checked: Show that the tests catch the stale listing, repeat refresh, disputed Install and misleading source confirmation. Give a short replay, file list and any limits. Leave the shared Linux and installed checks to T1766.
- 2026-12-26T21:37Z One private Store patch at build/t1799/review.patch, SHA-256 a127c31486a3dfb97f135a0a22db4edabcc06af5c85410e725f8e388b4e6a096. No dependency changes included.
  - Clean offline replay passed 177 Store and 22 Kit tests, nine controller checks, strict types and the workspace lock. Four controls each failed on the expected value.
  - Run bash build/t1799/replay all and bash build/t1799/replay controls. Each window must supply the same refresh owner. T1766 retains Linux and installed checks after T1765.
- 2026-12-26T21:39Z I compared all six sources with the T1798 candidate. Only the comment on how to share the refresh controller changed. I checked the patch digest and independently applied it to a clean archive.
  - The baseline passed 169 Store tests. The patch passed 177 Store and 22 Kit tests, nine controller checks, strict types and the lock check. Each of the four deliberate regressions failed at its own assertion.
- 2026-12-26T21:39Z done

## Result

One private Store patch adds eight regression checks to the regular suite. With two windows sharing the refresh controller, a disagreement hides the disputed listing, prevents a duplicate refresh and withdraws Install. A completed job stays visible even when its source can no longer be confirmed.

The checks cover changes the windows have observed. An unseen change before Install still needs the service. T1766 covers integration on Linux and the installed service after T1765 and T1789 land.
