---
id: T1222
title: Files — Use the updated private Trash mount and check both directories
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T1200
---

## Goal

OS T783 moved the second account mount to /home/.volume/<uid> so that services isolated from Home cannot reach it through another path. The new layout has not shipped.

Keep one production location. A session can lack Trash, even in the new layout. Require the files and info directories before any attempt. Preserve every user-visible name and the existing unavailable result.

## Done when

- [x] Check the production default on generated Linux accounts. Include a complete layout, each missing or wrong-kind directory and an absent mount. Verify ordinary Home stays untouched on refusal and the earlier mount is never a fallback.
- [x] Repeat move and Put Back on generated folders, including raw names. Update the Files spec with OS T783. Check the combined change on both Linux targets before landing.

## Log

- 2026-12-24T04:21Z started
- 2026-12-24T04:21Z Use kit/t1222-trash at 1c040cbc1. T1200 currently names the earlier mount in one place. Check the path and both child directories against the update in T783.
- 2026-12-24T04:22Z Updated spec 16 with the new location, why it is under /home and how to recognize an unavailable Trash. D516 and the rule for restoring an item are unchanged.
- 2026-12-24T04:22Z T1200 already checks both children with no-follow directory opens and closes the probe handles. I found one production path to update. Adding regular-file and default-path regressions and a generated Linux session with an otherwise working old-path mount.
- 2026-12-24T04:24Z Updated the single default and added absent-mount and wrong-kind checks. Files typecheck, whitespace and 42 Mac tests passed. Seventeen Linux cases await the generated two-mount replay. The comparison starts from the earlier code with the same tests.
- 2026-12-24T04:24Z Linux arm64 passed 60/60 on a generated private tmpfs. The old default opened the decoy. The changed default refused the decoy alone and every missing, regular-file or symlink variant of trash/info and trash/files, even with the older path still available. Ordinary Home contents survived, with no leftover probe handles.
  - The separate Home bind refused a direct cross-mount rename. Both directions through the new mount worked for five generated names including raw bytes. Fresh Put Back refused a replaced parent, then restored once the original returned.
- 2026-12-24T04:24Z checked: Check the production default on generated Linux accounts. Include a complete layout, each missing or wrong-kind directory and an absent mount. Verify ordinary Home stays untouched on refusal and the earlier mount is never a fallback.
- 2026-12-24T04:25Z The non-root Btrfs replay also passed 60/60 plus five real moves and fresh restores with no leftover payloads or records. The two Files changes are ready for review on kit/t1222-trash. Run bash build/t1222/control and bash build/t1222/btrfs sequentially from the main checkout. Generated arm64 namespaces only. The spec and combined Linux checks remain with the coordinator.
- 2026-12-24T04:27Z Verified the packaged control command independently. It waited 106 seconds for the shared slot, reproduced the old default, then passed all seven refusal cases, 60/60 focused checks and five transfers in each direction on the candidate. Evidence in build/t1222/control.log.
- 2026-12-24T04:27Z blocked: Awaiting Apps review and combined checks with the OS path and Files spec update.
- 2026-12-24T04:28Z unblocked
- 2026-12-24T04:28Z Spec 16 is on main in 87aacd830. Coordinator reproduced use of the old location before the patch. On the patch each disk passed 60 focused checks, five moves and five fresh restores. No records were left behind. The missing and malformed layouts left ordinary Home alone.
  - The combined Linux arm64 trial with T1220 passed 574 checks and skipped one for an absent helper. It waited 107 seconds for a slot and ran for 20 seconds. Signed b9d9fdca1 on kit/t1222-trash after T1220 and sent both coordinators the result.
- 2026-12-24T04:28Z blocked: Waiting on shared Kit verification on both Linux targets and landing. Real account migration remains with OS T783.
- 2026-12-24T04:30Z Kit accepted T1214, T1216, T1220 and T1222 in that order for the next shared tree. The current workflow 51506102329 precedes all four.
- 2026-12-24T05:00Z Compared 3becc92a1 with the OS T783 branch d61ed3204. The private mount, directory names and readiness checks agree. Sign-in still succeeds without Trash. Both OS account tests and a real upgrade remain separate.
- 2026-12-24T06:17Z T617 landed. OS reports 77 account checks passed in the private Trash trial, including a Home grant and a folder already open during deletion. T783 still needs the combined run with the new sign-out path. Installed Files remains a separate check.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Repeat move and Put Back on generated folders, including raw names. Update the Files spec with OS T783. Check the combined change on both Linux targets before landing.
- 2026-12-24T08:14Z done

## Result

Files uses the private Home Trash. Invalid layouts cannot redirect a move. Move and Put Back passed on generated Linux accounts. Spec 16 is updated in 87aacd830.
