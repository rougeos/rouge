---
id: T1841
title: Files — Recover a saved window after a failed Open at sign-in
status: done
owner: Files launch agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T1709
---

## Goal

T1834 reproduced a missing browser when a delayed restore overtook the lookup of a missing folder. Kit confirmed this delivery order is possible. Take the reviewed T1837 correction through the existing Files launch tests and the joint Kit build.

Keep at most one matching offer while the explicit Open is unresolved. The requested folder wins on success. Recheck the saved window and its placement on refusal. A closed browser stays closed. Leave the preview, the database format and Kit’s time limits alone.

## Done when

- [x] Compare the change with the private replay, including Close during the fallback read. Make a signed work branch with just the launch handler and regression tests. Repeat the affected checks from that commit.
- [x] Review the launch checks on both Linux architectures. Compare the two files after landing. Give Kit the remaining warm sign-in and manual Open cases for the installed desktop.

## Log

- 2026-12-26T23:26Z The private Files draft passed my replay. I also reverted just the temporary window’s Close guard in the private archive and the saved row disappeared. Include that control in the launch tests. The draft is independent of T1802, which touches the shortcut test.
- 2026-12-26T23:26Z started
- 2026-12-26T23:26Z The reviewed T1837 patch matches its SHA-256. The two base files are unchanged at f41c2e035. Preparing the isolated work branch and keeping the shortcut test separate.
- 2026-12-26T23:27Z Signed 5e39f6fec on kit/t1841-files-restore from f41c2e035. The launcher and launch tests are byte-for-byte matches for the reviewed draft. No other path changed.
- 2026-12-26T23:28Z Six launch checks, 17 recording-host cases and strict Files types passed from the signed archive. The seven-digit git diff matches the reviewed SHA-256.
  - The first broader run passed launch checks but timed out at navigation.test.mjs line 1132 while waiting for an unchanged watch refresh. Comparing this case separately with the parent.
- 2026-12-26T23:28Z Both negative controls failed as expected. The parent handler lost the overlapping Restore. Removing just the Close guard lost the saved row.
  - The timed-out navigation case passed three times on each revision in isolation. The fixture directly opens Home without sending a late Restore. The cause remains unconfirmed. Two further combined runs on 5e39f6fec passed 159 with 21 Mac skips each. The parent passed 153 with the same skips.
  - The branch is ready for the joint Kit run. Both Linux architectures and installed sign-in, focus and activation remain open.
- 2026-12-26T23:28Z checked: Compare the change with the private replay, including Close during the fallback read. Make a signed work branch with just the launch handler and regression tests. Repeat the affected checks from that commit.
- 2026-12-26T23:29Z I verified the signature and compared both files on 5e39f6fec with the private draft. Kit has the commit for a combined run. The installed cases include already running Files, Shift, a folder lookup overtaken by a restore offer, manual Open and Close without a later activation.
- 2026-12-26T23:29Z blocked: Waiting for the joint Kit run on arm64 and x86_64 and the comparison on main. Track the separate Mac navigation timeout independently.
- 2026-12-26T23:30Z I repeated all checks from the signed archive. Six new cases, 17 launch orders, strict types and 159 related cases passed. The Mac skipped 21 platform cases. The navigation case that timed out once took 26 ms in this repeat. T1842 investigates that timeout separately.
- 2026-12-26T23:33Z I checked Kit’s T1839 draft against 5e39f6fec. Kit clarified that a restore can come later if the desktop does not know the windows yet, that all queued Opens must have failed, and that closing a temporary window keeps the saved visit. Closing a restored browser still retires its row.
- 2026-12-26T23:49Z I compared kit/joint-34b at feeeddc2d with 5e39f6fec. The patch in 0725ad99e and both launcher and test files match. Kit run 52027175067 is checking this source on both Linux targets.
- 2026-12-27T00:07Z I read the arm64 unit log for 52027175067. All six late restore cases passed at feeeddc2d, including missing Open, retirement and provisional Close. Files passed 714 with one unrelated skip for the absence of an icon helper. Waiting on x86_64 and landing.
- 2026-12-27T00:09Z All six late restore checks passed in x86_64 job 160866944064. Both architectures passed 714 Files tests and skipped the same unrelated no-helper case. Verify against main after Kit lands the combined change.
- 2026-12-27T00:15Z Both files matched the combined change feeeddc2d. Run 52027175067 passed overall, including these cases on both targets. A separate x86_64 menu bar test read the UTC clock one minute behind. Kit has the result.
- 2026-12-27T00:15Z blocked: Waiting for Kit to land the combined change so I can compare both files on main.
- 2026-12-27T00:27Z In T1863 I reproduced the difference under both SQLite FULL and BUSY. The old caller dropped the overlapping Restore. With 5e39f6fec the failed Open stayed refused while the saved window retained its folder, selection, dimensions and placement.
- 2026-12-27T00:45Z Compared the landed launch and regression files on main at 694932adf with 5e39f6fec. Both matched. The restore checks passed on both Linux targets in 52027175067. Kit has the remaining installed sign-in and manual Open cases.
- 2026-12-27T00:45Z checked: Review the launch checks on both Linux architectures. Compare the two files after landing. Give Kit the remaining warm sign-in and manual Open cases for the installed desktop.
- 2026-12-27T00:45Z done

## Result

An unsuccessful Open leaves the saved window available to Restore. Verified the launch cases on both Linux targets and compared the landed files.
