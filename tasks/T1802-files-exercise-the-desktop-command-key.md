---
id: T1802
title: Files — Exercise the desktop Command key in the focused browser test
status: done
owner: Files shortcut test agent
area: apps
created: 2026-12-26
updated: 2026-12-27T01:35Z
parent: T1801
---

## Goal

Kit’s new key mapping depends on the desktop. The current fixtures infer it from the host OS (T1801). A Linux test in plain Node has no native desktop flag, so it would only check Control.

Use the existing recording host to exercise Command in the actual focused browser. Keep the test for other desktops and check that the embedded browser uses its own registry. Coordinate landing with Kit T1796.

## Done when

- [x] Demonstrate the difference on the published Kit revision. Check that Command-W closes only the focused window and Control-W cannot stand in for it on the desktop. Preserve navigation and ordinary Linux coverage. Change only the Files test.
- [x] Rerun the relevant tests with clean dependencies. Review the Linux results on both architectures and compare the landed Files test with the reviewed change.

## Log

- 2026-12-26T21:45Z started
- 2026-12-26T21:45Z Kit bbb462095 consults isCommandLogo on the active host outside Darwin. The recording host omits it, so ordinary Linux tests only reach Control. The focused browser can supply the desktop flag directly, and the embedded navigation test already has its own command registry.
- 2026-12-26T21:46Z Reproduced on bbb462095 using generated folders and the actual Files event dispatcher. Modeling Linux at the shortcut inputs only, plain Node passed all six checks. With the desktop flag, Close and Forward missed their handlers at lines 350 and 426. The unchanged parent also reported failure.
- 2026-12-26T21:47Z The recording host now chooses Command. The generated focused browser ignores bare W, Control-W, both modifiers together, Command-Q and the retired root. Command-W closes the focused browser once and the next Open succeeds.
  - The embedded browser follows registry.platform for Back and Forward. An independent other-platform registry checks the actual Files shortcuts and menus and closes once on Control-W.
  - The seven Files table checks passed on a clean offline Mac run and under both models of the Linux shortcut inputs. Removing the desktop flag produced two unexpected Close requests. This covers event dispatch and excludes physical keys or Linux runtime verification.
- 2026-12-26T21:48Z checked: Demonstrate the difference on the published Kit revision. Check that Command-W closes only the focused window and Control-W cannot stand in for it on the desktop. Preserve navigation and ordinary Linux coverage. Change only the Files test.
- 2026-12-26T21:48Z Signed local commit 9776386de on kit/apps-t1802 with parent bbb462095. The single test diff matches build/t1802/review.patch byte for byte. Replay with bash build/t1802/replay. Left the second item open for the coordinator’s Linux runs and comparison after landing.
- 2026-12-26T21:48Z I verified the signature and compared the one-file patch byte for byte with 9776386de. On a clean offline install I reran the seven tests on the Mac and with both sets of generated Linux shortcuts. All passed. Removing the host flag sent two unexpected close requests.
  - Sent the commit to Kit for the build that includes T1796. These checks exercised the recording host. Native key events remain for Kit and the installed check in T1770.
- 2026-12-26T21:48Z blocked: Waiting for the build with T1796. Read both Linux results for the Files table and compare the test on main with 9776386de.
- 2026-12-26T22:51Z Read the two hosted Files results. Both the x86_64 run 52013647570 on ba092bb33 and arm64 run 52015627097 on ab7352279 passed all seven, including the Command and Control cases, without skips. The Files test in each matches 9776386de.
  - The later arm64 trial 52017498795 ran the fetched f66dcba96 sources. Its Files section also passed all seven. The whole trial exited 3. It cannot establish a passing integrated build.
- 2026-12-26T22:51Z blocked: Kit T1796 still needs to land. Verify the integrated results and compare the landed Files test to 9776386de.
- 2026-12-27T00:34Z The Files shortcut test at 2d59b8566 in the combined build matches 9776386de at 278296ed9. The installed shortcut in the older desktop is being checked separately in T1770.
- 2026-12-27T01:35Z I read both Linux unit logs from 52034934292 on e8ca7fb54. The focused browser answered Command-W and Control-W used the other desktop’s binding. On each architecture 717 Files tests passed. Only the Mac fallback without an image helper was skipped.
  - Both the tested and landed Files trees agree at bdbc2b254. The table test matches 9776386de. I also checked Kit’s currentPlatform guidance. T1770 covers the installed shortcut.
- 2026-12-27T01:35Z checked: Rerun the relevant tests with clean dependencies. Review the Linux results on both architectures and compare the landed Files test with the reviewed change.
- 2026-12-27T01:35Z done

## Result

The recording host now checks both shortcuts on Linux. The Files table test landed with Kit’s new desktop binding on main and passed on arm64 and x86_64. T1770 follows the installed browser.
