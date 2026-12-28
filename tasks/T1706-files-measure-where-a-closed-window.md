---
id: T1706
title: Files — Measure where a closed window reopens on the desktop
status: done
owner: Files placement agent
area: apps
created: 2026-12-26
updated: 2026-12-28T21:05Z
parent: T1490
---

## Goal

T1490 gives Files the placement ID of the last window closed. Check the two cases that do not need session restore on a disposable guest. T1684 and T1509 cover restart separately.

Use the delivered Files launcher on a compatible installed image when available. If the image predates 022b60835, identify the installed inputs and try that Files revision with the guest’s own compositor separately. Keep an installed result distinct from any staged comparison.

## Done when

- [x] Record the image, app revision and launch route. Move and resize a window, close it and check the first new window’s position, size and folder against the old one.
- [x] Close two distinct windows in both orders. Check that only the next window takes the last place and its neighbor has a different identity. Record which observations need a newer image.
- [x] Check the actual window bounds, not just the stored IDs. Save a replay or report the exact missing input for the installed check, then stop the guest.

## Log

- 2026-12-26T15:22Z started: Checking installed Files, compositor and Kit revisions before boot. Close and reopen stays separate from desktop restart.
- 2026-12-26T15:24Z The three sealed arm64 disks available locally pin Files, Kit and the compositor at 013dce3f2, before T1490. Checking the installed test controls and launch route for a separate staged comparison of Files 022b60835.
- 2026-12-26T15:25Z Files 022b60835 has one active browser. A second Activate returns without creating another and Open changes the current visit. There is no New Window menu, shortcut or other browser creation command. Kit refuses a separate instance of this windowless app. The two-window check needs an additional browser command.
- 2026-12-26T15:29Z Prepared the unmodified Files 022b60835 entry and checkout command with the local build tools, 448 KiB with no warnings. A normal start outside the installed unit hands its launch to that unit's older build. Using Kit's test-only independent process, a fresh data folder and a separate app unit for the comparison after closing the installed control. Checking the compositor's own map and recorded owner after each resize.
- 2026-12-26T15:31Z Real 1280 × 800 compositor on the arm64 TEST disk of 6e5423c55, run 51953769831. Opened a generated folder and used the guest tablet to drag, resize and close. Each started at (150, 97) sized 980 × 600 and closed at (82, 142) sized 886 × 528.
  - The installed 013dce3f2 process opened by GIO and reactivated over the bus returned to the original rectangle. The separately staged 022b60835 bundle reopened at exactly the dragged rectangle. It used two consecutive test launches with one app folder, in the same signed-in session. Each version reopened Home with a fresh row, and only the staged build reused its placement ID.
  - The compositor's live window bounds matched its saved records for the Files app identity. From a separate process, checked copies of the quiescent database and log for stable bytes and integrity. The private guest stopped in 80 seconds, with both locks released.
- 2026-12-26T15:31Z checked: Record the image, app revision and launch route. Move and resize a window, close it and check the first new window’s position, size and folder against the old one.
- 2026-12-26T15:31Z checked: Check the actual window bounds, not just the stored IDs. Save a replay or report the exact missing input for the installed check, then stop the guest.
- 2026-12-26T15:31Z Coordinator replay verified the image pins, bundle hashes, compositor map and database records, and the stopped guest. Recheck through the ordinary installed launcher when T1711 is available. T1709 covers the other browser.
- 2026-12-26T15:31Z blocked: Waiting for T1711 to repeat the single-window result on the installed app and T1709 for the two-window comparison.
- 2026-12-26T15:31Z Offline replay passed for both builds. Removed the disposable clone, its generated account and temporary credentials after verifying QEMU and the TPM stopped. The next matching TEST pin can perform the installed GIO and Activate comparison. It still needs a way to open two independent browsers in one Files process for both close orders.
- 2026-12-26T15:31Z blocked: The second close-order check requires a supported second browser in Files. The installed comparison for the new code also needs a TEST pin including T1490. The isolated desktop comparison for one window is complete.
- 2026-12-26T15:32Z blocked: Waiting for T1711 to repeat the single-window result on the installed app and T1709 for the two-window comparison.
- 2026-12-26T15:33Z The OS coordinator will include close and reopen after moving and resizing in the T1711 test PC check. Asked for the observed bounds and folder. A second window remains with T1709.
- 2026-12-26T17:09Z OS merged build 28 in c58e166b8. T1711 will check the moved browser when the image finishes building. The inspection of two windows still needs T1709.
- 2026-12-26T19:00Z On the test PC, installed Files on main's image (desktop 4d1679ffb), by hand.
  - One window moved and sized while in Documents, closed with its button and opened again: same place, same size, Home. The folder did not come back.
  - Two windows closed in both orders: not done there.
- 2026-12-26T19:03Z I compared the bounds from the installed desktop on image 4b00596c4, Kit 4d1679ffb, with the staged T1706 result. Files opened from the strip at 980 × 600 at (822, 449). OS selected Documents and moved and resized it to 860 × 519 at (1142, 309).
  - After closing with the button and opening from the strip again, it showed Home at exactly 860 × 519 at (1142, 309). The single window keeps its placement and starts a new visit.
- 2026-12-26T19:03Z blocked: The installed one-window comparison passed. T1709 needs two live browsers before checking both orders of closing.
- 2026-12-28T11:54Z T1709 is on main at b34265fc0. Start Files from the strip, open a subfolder and press the system shortcut key with N. Move and resize the two windows differently. Close them in each order and compare the next two placements to the measured bounds.
- 2026-12-28T11:54Z blocked: Waiting for an installed desktop with b34265fc0. Both orders passed in launcher tests. The bounds after closing and reopening still need to be measured on the installed system.
- 2026-12-28T11:57Z blocked: Waiting for measured bounds from the installed desktop on joint image 18. OS will check both close orders alongside T1490 and T1709.
- 2026-12-28T15:32Z blocked: Waiting for measured bounds on image 19, now the next installation after 17. OS will check both close orders with T1490 and T1709.
- 2026-12-28T19:16Z blocked: Waiting for the measured bounds in both close orders on the combined image through 21 with T1490 and T1709.
- 2026-12-28T21:00Z On image 1.20261228.8253 with Kit 64 at 642944739, the launcher opened Files and Ctrl+N offset the second window by 32 points in each direction. I compared full desktop pictures. Both 980 × 600 windows kept their positions at (246, 139) and (1242, 527) through sign-out and sign-in.
  - Closing the left window first and the right one last placed Home at (1242, 527) on the next launch. Asked OS to check the other order and the new neighbor.
- 2026-12-28T21:00Z blocked: Waiting for the reverse close order and a second window beside the reopened one on the test PC.
- 2026-12-28T21:05Z I compared both full desktop pictures from the reverse order on image 1.20261228.8253. Downloads at (1282, 546) closed first and Documents at (254, 205) closed last.
  - The launcher opened Home in Columns at (254, 205). Ctrl+N opened another Home at (822, 405) without moving the first. Each measured 980 × 600. The launcher checks in T1709 cover distinct identities.
- 2026-12-28T21:05Z checked: Close two distinct windows in both orders. Check that only the next window takes the last place and its neighbor has a different identity. Record which observations need a newer image.
- 2026-12-28T21:05Z done

## Result

Both close orders passed on the installed Kit 64 desktop. Only the first new window took the last closed window’s place. The earlier resize trial also preserved the size.
