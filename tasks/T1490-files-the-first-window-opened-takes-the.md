---
id: T1490
title: Files: the first window opened takes the place of the one closed last
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-28T21:05Z
parent: T423
---

## Goal

Found by the OS side in the code, 2026-12-24, not seen on a screen yet: a Files window that is closed loses its row, and the next start gives its window a new random id. The desktop knows a window by that id, so it places the new one as new.

What is meant: the first window that Files opens while it has none takes the id of the one that was closed last. The desktop then puts it where that one was. Its folder is not part of this.

A second window beside it gets an id of its own, as today.

Waits for the owner's answer on T423, question 1. The framework needs no change: it takes the id it is given at the window's first render.

## Done when

- [x] Files is closed with its last window and opened again: the window is where it was, with the size it had
- [x] With two windows closed one after the other, the first new one takes the place of the last closed; the next is placed as new
- [x] After a restart with windows open, each still comes back at its own place

## Log

- 2026-12-24T18:47Z blocked: the owner's answer on T423
- 2026-12-25T01:26Z Seen on the test PC (lab image of ab7a8fe60), a Files window at Downloads, moved, then a restart of the computer: Files opens at Home and at the place of a new window.
  - Its row is in windows.sqlite with the right folder; nobody asks for it. That comes with step 3 of T426, which is not on main yet, so item 3 here is not true today.
  - Until then every restart leaves one more row: 41 on that computer, all but one at Home. Rows that nobody will ask for again need an end, also after step 3.
- 2026-12-26T09:51Z unblocked
- 2026-12-26T09:51Z The owner said yes on T423: always back where it was (D245). Nothing of the framework is missing for this; "Give the id from the window's first render on" in kit/docs/app-structure.md says how.
- 2026-12-26T13:39Z D245 settled the placement rule. Files should keep the last closed window’s position without reopening its old folder. Checking the database and first window identity against T426 before the next implementation.
- 2026-12-26T13:46Z started
- 2026-12-26T13:49Z The current code uses the same key for SQLite writes, the first Window ID and the Open answer. Reusing that key directly would let an older controller write to the replacement. I will keep a fresh row key and save only a placement ID at explicit close.
  - Kit T426 still needs its restore launch. Existing restore keys and unrelated rows must remain available. The generated host can observe the initial ID and size, but cannot show physical placement.
- 2026-12-26T13:53Z Reproduced three failures against ab7de7994 using generated launches. Both a new first frame and a reopened Open acknowledgement used a new placement after explicit close. Kit expects the window ID shown on screen in that reply.
- 2026-12-26T13:55Z First candidate separates desktop placement from the SQLite row that owns the folder, selection and sidebar. A first frame reads only the available ID. Creating its row checks the saved windows again in case another one opened during the read.
  - The three regressions now pass. Initial Files types and 112 generated checks passed, 19 platform-specific checks skipped here. Next I am checking both close orders, concurrent startup, a failed first render and the v5 upgrade.
- 2026-12-26T13:56Z Kit clarified that an empty restore reply cannot say whether more windows will be offered later. The first candidate waited for the entire saved list to empty, which would block placement indefinitely on a database with unclaimed rows.
  - I am changing eligibility to the first new browser without another mounted or pending browser. Keep every unrelated row, and reserve each saved window’s own placement for its later restore.
- 2026-12-26T14:00Z Both close orders, an unrelated late restore, stale controller writes, a failed launch and a racing placement claim passed. A v5 database kept its saved window and pending transfer through rollback and migration to v6.
  - Using Kit’s React reconciler and a generated native host, the first window carried the retired placement ID. The Open answer resolved to the root of that window even though its SQLite key differed.
- 2026-12-26T14:00Z Kit confirms an empty initial restore does not rule out a later offer. First means no current window on an ordinary launch. Preserve dormant windows for now. T1678 tracks retiring obsolete rows once the framework can notify Files of restore requests.
- 2026-12-26T14:02Z The seven-file run passed strict types and all placement checks. One navigation fixture matched the existing T1532 failure at navigation.test.mjs line 254, where Home was still current instead of Work. Replaying unchanged and leaving that fixture for its own task.
- 2026-12-26T14:02Z The unchanged replay passed strict Files types and 228 checks across the seven suites. Another 22 Linux or native cases were skipped on the Mac. This confirms the generated first frame and acknowledgements. Verifying actual placement, display fitting and a full desktop restart still needs the desktop.
- 2026-12-26T14:03Z Signed and verified 379739246 on local kit/t1490-placement from ab7de7994. Sent the isolated patch and replay for review. No push.
  - A future desktop restore by placement ID must resolve that ID to the saved key. Unknown rows remain available, with retirement tracked under T1678. The physical checks remain open.
- 2026-12-26T14:07Z Compared the placement migration against T1637, including the transaction guard for transfer writes. The saved row key stays distinct from the ID returned to the desktop. A later desktop request for that ID must resolve the saved key before opening.
  - Testing with the T1532 fixture change at ed884997c in hosted arm64 run 51958783420. Check by 14:20 UTC. The physical position and size still depend on Kit.
- 2026-12-26T14:10Z The arm64 trial 51958783420 passed on ed884997c. All 681 Files passes include both closing orders, a late restore, a competing placement, a stale write, schema upgrade and the interrupted copy. One helper case skipped. All 65 window cases passed. Every first draw showed 22 correct rows.
  - The x86_64 trial 51959078980 is running. Check by 14:23 UTC.
- 2026-12-26T14:10Z Found the integration point on Kit’s restore candidate 7051073c9. It currently treats a desktop ID as the database key. After reusing a position these differ. Asked Kit to coordinate the lookup and the first frame before combining them.
- 2026-12-26T14:13Z The x86_64 trial 51959078980 passed on ed884997c. Matched all 65 window checks, three complete first draws and 681 Files passes on arm64. Each trial skipped one helper check. Neither trial exercises the new desktop restore delivery. The shared Linux run follows the navigation fixture and restore integration reviews.
- 2026-12-26T14:14Z Kit confirmed T1490 lands first. On top of that, prepare the Files part of 7051073c9 with the desktop ID resolved to its own saved row at restore. Kit will integrate it with T1509.
  - Both hosted trials on ed884997c passed. The additional T1532 fixture correction is on f99374913. Hosted arm64 trial 51959606393 includes Clippy, unit tests and the affected window checks. Check by 14:33 UTC.
- 2026-12-26T14:25Z Hosted arm64 trial 51959606393 on f99374913 passed in 45 s of preparation and 453 s of checks. Clippy, types, unit suites and 65 Files window checks passed. The first three frames each showed the right 22 rows.
  - Joint Linux run 51960731048 on kit/t1490-apps started at 14:23 UTC. Check by 15:16 UTC. Kit T1509 will take the Files restore changes in T1684 separately.
- 2026-12-26T14:42Z Read the arm64 unit results from 51960731048. All 13 new placement checks passed, with 681 Files passes and one helper skip. The full window checks and x86_64 results are pending.
- 2026-12-26T14:46Z Read the arm64 window results from 51960731048. All 65 passed, including answering.two. The three first frames each showed the expected 22 rows without an empty or previous listing. The x86_64 build followed arm64 and is still running.
- 2026-12-26T15:03Z Run 51960731048 started its x86_64 build at 14:45 UTC after the arm64 jobs. The x86_64 tests started at 14:51. The installed restore check still depends on T1509.
- 2026-12-26T15:04Z The x86_64 unit job in 51960731048 passed all 13 placement checks, with 681 Files passes and one helper skip. I also reapplied the tested Files tree to 833f63443 and checked strict types and seven local suites. 228 passed and 22 skipped. Still waiting for x86_64 window checks.
- 2026-12-26T15:09Z Landed in 022b60835. Joint run 51960731048 passed in about 45 minutes. Both architectures passed all 65 window checks with the same case names and all three first frames showed 22 correct rows. Each had 912 app passes with two helper skips. The T1684 restore change is with Kit. Check actual placement and size in the installed desktop.
- 2026-12-26T15:15Z Checked the next Files changes on Kit’s proposed single-process database, f5f574499. Types and 409 local tests passed, with 90 skips. The OS team is updating two installed readers in T1704. The Files guide still describes schema version 4. Correct the migration and placement notes for version 6.
- 2026-12-26T15:21Z T1706 checks close and reopen with one and two windows on the desktop. Restart with open windows still needs Kit T1509 and T1684.
- 2026-12-26T15:26Z A second Activate does not create a second browser. Open visits a folder in the current browser. T1706 can check one window on the desktop. T1709 covers the New Window command and the two-window check after T1684.
- 2026-12-26T15:31Z Replayed the T1706 evidence against the arm64 guest. After a resize and close, the staged 022b60835 browser opened Home at the exact prior bounds of 886 × 528 at (82, 142), with a new database row. The installed 013dce3f2 browser returned to the original 980 × 600 at (150, 97).
- 2026-12-26T16:47Z blocked: T1711 will supply the installed desktop for T1706. T1709 covers the second browser and T1684 the desktop restore offer. A staged single browser has passed, with no installed result yet.
- 2026-12-26T19:03Z T1706 passed on the installed test PC with image 4b00596c4. After closing from Documents, Files opened in Home at the same 860 × 519 size and (1142, 309) position.
- 2026-12-26T19:03Z checked: Files is closed with its last window and opened again: the window is where it was, with the size it had
- 2026-12-26T19:03Z blocked: Check the two close orders when T1709 provides two browsers. Check restart with open windows on the image with T1684 and T1509.
- 2026-12-26T19:05Z Also checked both Files suites on main 4995895dc in run 51990147267. All 74 native checks passed on each, including files-restore.back. The installed test PC result above covered closing a single window.
- 2026-12-28T03:51Z OS confirmed that the installed desktop 45 session restored a single tall Files window in place after sign-out and sign-in. This covers one open window. T1709 is still needed to check both orders of closing two windows and to restore both after a restart.
- 2026-12-28T03:51Z blocked: Waiting for two Files windows in T1709 to verify both close orders and a full restart with both windows open. The single-window sign-in check passed.
- 2026-12-28T11:54Z T1709 landed at b34265fc0. Both Linux desktop jobs in 52288476355 restored Work and Home at their original positions with independent selections. Both orders of closing passed at the controller level. Still need to measure the actual bounds after both orders and on sign-in on the installed image.
- 2026-12-28T11:54Z blocked: Waiting for the installed image containing b34265fc0 to measure both close orders and both windows on a fresh sign-in with T1706 and T1709.
- 2026-12-28T11:57Z blocked: OS scheduled both close orders and both windows after a fresh sign-in on joint image 18. The seventeenth predates the new launcher.
- 2026-12-28T15:32Z blocked: Waiting for the installed Files run after OS moves the test PC from image 17 to 19. Check both close orders, reopen from the launcher and restore both windows after sign-in with T1709 and T1706.
- 2026-12-28T19:16Z blocked: Waiting for the installation through image 21 at c679471ad. Compare both close orders and the position on reopening from the launcher with T1709 and T1706.
- 2026-12-28T21:00Z Compared full desktop pictures before sign-out, after sign-in and after relaunch on 1.20261228.8253 (Kit 64). Both 980 × 600 windows returned once at their original positions. Documents was at (246, 139) and Downloads at (1242, 527).
  - After closing Documents and then Downloads, Home opened at (1242, 527). OS has the request to reverse the close order and open a second window.
- 2026-12-28T21:00Z checked: After a restart with windows open, each still comes back at its own place
- 2026-12-28T21:00Z blocked: Waiting for T1706 to close Downloads first and Documents last, reopen from the launcher and check that Ctrl+N places the next window separately.
- 2026-12-28T21:05Z Reversing the close order on image 8253 put Home at the Documents position (254, 205). Ctrl+N placed the next window at (822, 405). The first stayed put.
  - The OS coordinator also confirmed that a restart from the system menu restored an open Files window at (1282, 546). T1706 records the measured bounds.
- 2026-12-28T21:05Z checked: With two windows closed one after the other, the first new one takes the place of the last closed; the next is placed as new
- 2026-12-28T21:05Z done

## Result

Files opens Home at the last closed window’s position and size. The next window gets a separate position. Both orders passed with the installed launcher. Open windows kept their own positions across sign-out.
