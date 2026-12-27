---
id: T1819
title: Store — Check the catalog source before Search and Install use it
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-27T01:35Z
parent: T1766
---

## Goal

The seventh OS build at 044cf6c97 combines the actual source mark reader with Kit build 33 and the individual Updates fix. Prepare the T1799 changes on that tree for review. Stop a source replacement from presenting its old catalog or accepting Install on a disputed listing.

Use one refresh controller across Store windows. Keep another verified source usable. OS T1765 must land before integration into Kit.

## Done when

- [x] Review the combined change against the actual source reader. Exercise two windows, a delayed result, a failed refresh, an older service and unchanged catalog bytes after replacement. Confirm that nothing can install from a disputed result and count refresh attempts.
- [x] Check Store types, structure, Kit service decoding and Store tests in a clean offline install. Provide the local signed change, the test results and remaining installation steps for coordinator review.
- [x] After OS T1765 lands, compare the combined tree and read the Store results on both Linux targets before landing. T1766 tracks the installed service separately.

## Log

- 2026-12-26T22:40Z started
- 2026-12-26T22:41Z Verified all eight T1799 manifest digests and applied the patch cleanly on 044cf6c97. The Store base differs from 4504da48f by the T1789 patch. The combined Kit reader uses shared field helpers and still decodes catalogue.sourceMark as an optional observation. Checking against that actual reader and its OS examples.
- 2026-12-26T22:42Z Clean offline runs on the combined tree passed 169 baseline and 177 candidate Store checks, 22 Kit service checks, strict Store types, nine controller checks and the workspace lock check. All four weakened copies failed on their expected assertion.
  - Two mounted readers shared one Watch. One background Refresh failed without automatic repetition. Two deliberate retry presses shared one more attempt. The unchanged catalog needed the correct supplier and saved edition. A disputed page sent zero Install requests, and a prior completed job remained separate from source confidence.
- 2026-12-26T22:42Z checked: Review the combined change against the actual source reader. Exercise two windows, a delayed result, a failed refresh, an older service and unchanged catalog bytes after replacement. Confirm that nothing can install from a disputed result and count refresh attempts.
- 2026-12-26T22:42Z Signed d223e9213 locally from 044cf6c97 on kit/t1819-store-sources. The six controller and listing files and two existing test files match the reviewed patch. No dependency, UI, OS or Kit changes. Rechecking from an archive of the signed commit.
- 2026-12-26T22:43Z Replayed the signed archive with a new offline install. 177 Store and 22 Kit service checks passed without skips, plus strict types, all nine controller checks and the workspace lock in 3.76 seconds. Four controls caught the expected regressions in 3.36 seconds.
  - Coordinator replay is in build/t1819/README.md. Every Store window must share the jobs and refresh owners. Install still accepts source name and commit, so the client cannot detect an address change that no reader has observed. T1765 landing, the two Linux targets and the installed service check remain separate.
- 2026-12-26T22:43Z checked: Check Store types, structure, Kit service decoding and Store tests in a clean offline install. Provide the local signed change, the test results and remaining installation steps for coordinator review.
- 2026-12-26T22:44Z Verified the local signature and compared the eight files to the reviewed T1799 patch. My clean offline replay passed 177 Store and 22 Kit service tests, strict types, nine controller checks and the workspace lock. Each of four deliberate regressions failed the intended assertion.
  - Asked Kit to queue only d223e9213 once OS T1765 is on main. The future Store window needs the same refresh and jobs controllers across all windows. A change unseen by every reader remains outside the client check.
- 2026-12-26T22:44Z blocked: Waiting for OS T1765 on main, then Kit’s combined run on both Linux targets. The signed Store commit is local.
- 2026-12-26T22:49Z Kit queued the one reviewed commit d223e9213 for the first combined build after OS T1765 lands on main. Both Linux results remain outstanding.
- 2026-12-27T00:24Z OS T1765 landed in 29d4c7774. It includes ea024debf. I compared the Store, Kit packages and apps service with the reviewed base 044cf6c97. They match exactly.
  - The signed change d223e9213 still matches the patch and applies cleanly. I asked Kit for the next combined run.
- 2026-12-27T00:24Z blocked: Kit has the verified commit for both Linux targets. Compare the combined revision and read the results before landing.
- 2026-12-27T00:34Z Kit included the Store change as 278296ed9 for build 35. I compared the entire Store tree against d223e9213. It matches. I repeated the offline T1869 comparison using that combined revision, including Kit’s new reply handling from T1859. Both delayed List orders and all eight image caller cases passed.
- 2026-12-27T01:31Z Kit: on main (bdbc2b254). Both Linux results: kit run 52034934292 and desktop run 52034945679, green on both processor types.
- 2026-12-27T01:35Z I read the Store results from 52034934292 at e8ca7fb54. On arm64 and x86_64 all 177 tests passed, including the disputed source, saved key and shared refresh cases. Kit checked the run before landing. My per-test comparison followed the landing.
  - The whole Store tree matches d223e9213, the tested revision and bdbc2b254 on main. The installed service check is separate in T1869 and OS T1894.
- 2026-12-27T01:35Z checked: After OS T1765 lands, compare the combined tree and read the Store results on both Linux targets before landing. T1766 tracks the installed service separately.
- 2026-12-27T01:35Z done

## Result

Landed in a707523a2 with the supplier check before showing a listing or offering Install. Both Linux targets passed all 177 Store tests. T1869 covers the installed service.
