---
id: T1846
title: Files — Keep a visible folder link usable across two refreshes
status: done
owner: Files navigation agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T943
---

## Goal

A visible link can stay disabled in Open and Save when two folder refreshes overlap the lookup. T1842 reproduced this with an unchanged listing and one report of the visible rows.

Take the reviewed fix through the existing Files checks. Wait for an outstanding refresh at each of the two checks. Reject changed or canceled readings and keep exactly one link lookup. Leave the design, launcher and timeouts alone.

## Done when

- [x] Make a signed work branch with only the folder cache change and the navigation regression. Confirm the old failure on the parent and both unchanged and changed readings after the fix. Report strict types, focused checks and platform skips.
- [x] Compare the two files with the combined branch. Read both Linux results for the original and new link tests, then check the landed files on main.

## Log

- 2026-12-26T23:35Z started
- 2026-12-26T23:37Z The two Files paths match the T1842 review base on e84f081bd. Confirmed the reviewed patch digest before applying it.
- 2026-12-26T23:37Z Signed 033266914 on kit/t1846-folder-links from e84f081bd. The complete diff matches the T1842 patch byte for byte. Only folderCache.ts and navigation.test.mjs changed.
- 2026-12-26T23:37Z The parent failed the added regression at the disabled link assertion and passed the original. Both passed from the signed archive.
  - The two delayed rename orders each produced Photos from one lookup on 033266914. The parent lost both results until a second visibility report.
- 2026-12-26T23:38Z An added row changed the listing and stamp, aborted the old check and left the fresh non-folder disabled. Deliberately dropping the lookup failed both tests in a private copy.
  - Strict Files types passed. The signed launch, navigation and window state suites passed 154 with zero failures and 21 platform skips, including the Linux byte-name link check. Combined Linux results and landing remain open.
- 2026-12-26T23:38Z checked: Make a signed work branch with only the folder cache change and the navigation regression. Confirm the old failure on the parent and both unchanged and changed readings after the fix. Report strict types, focused checks and platform skips.
- 2026-12-26T23:39Z I verified the signature and matched the two files and full patch to the T1842 review. My first archive omitted the theme required by filesTable. After including it, strict typing and four suites with T1802 and T1841 on 0f8daa76e passed 167 tests, including both refresh cases. The Mac skipped 21 platform cases.
  - Kit has the local commit for the next available combined run.
- 2026-12-26T23:39Z blocked: Await the combined revision from Kit, both Linux results and the comparison on main.
- 2026-12-26T23:40Z Kit reviewed 033266914 and queued it with T1841 for the next run of joint-34. The desktop notice check that stopped the previous run is under repair.
- 2026-12-26T23:49Z I compared kit/joint-34b at feeeddc2d with 033266914. Both files and the patch in 530453c67 match. Kit run 52027175067 is checking the original and second refresh on both Linux targets.
- 2026-12-26T23:54Z I replayed the T1851 activation check against feeeddc2d and the earlier cache. Both Open and Save retained a valid linked folder through two unchanged refreshes on the combined source. At 23:53 UTC the hosted arm64 unit job was still running. The two Linux results and landing remain open.
- 2026-12-27T00:07Z In the arm64 unit log for 52027175067 both the original and second-refresh cases passed at feeeddc2d. The only Files skip concerned a missing icon helper. Waiting on x86_64 and landing.
- 2026-12-27T00:09Z Both refresh checks passed on x86_64 in job 160866944064. Both architectures now have the same Files result. Check the landed source on main after Kit’s combined run.
- 2026-12-27T00:15Z Both files matched the combined change feeeddc2d. Run 52027175067 passed overall, including these cases on both targets. A separate x86_64 menu bar test read the UTC clock one minute behind. Kit has the result.
- 2026-12-27T00:15Z blocked: Waiting for Kit to land the combined change so I can compare both files on main.
- 2026-12-27T00:45Z Compared both landed files on main at 694932adf with 033266914. Both matched. The navigation checks passed on both Linux targets in 52027175067.
- 2026-12-27T00:45Z checked: Compare the two files with the combined branch. Read both Linux results for the original and new link tests, then check the landed files on main.
- 2026-12-27T00:45Z done

## Result

A visible folder link remains usable through two unchanged refreshes. A changed reading still replaces stale information. The original timeout had no event trace to establish its cause.
