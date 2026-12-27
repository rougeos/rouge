---
id: T1770
title: Files — Close the focused browser with the standard keyboard shortcut
status: done
owner: Files commands agent
area: apps
created: 2026-12-26
updated: 2026-12-27T01:57Z
parent: T1490
---

## Goal

On the installed desktop, Control-W did nothing while the close button worked. Files currently registers Back and Forward but omits Kit’s Close Window command.

Let the focused browser take the same close path from the standard shortcut as from its button. Keep Files running after the last window closes (D225). Leave transfer handling, the separate Quit choice and the New Window design unchanged.

## Done when

- [x] Reproduce the missing shortcut, verify the standard command on the real Files keymap and check the focused window’s close path. Preserve history and selection shortcuts, and keep a preview from closing its host.
- [x] Review the change and check Files on both Linux architectures with Kit. Verify the shortcut in the installed browser when that image is available.

## Log

- 2026-12-26T20:07Z Kit offered the thirty-second build. Use a separate Files commit, independently of Store work in T1760. The launcher already distinguishes an explicit close from session end. Confirm that the shortcut follows that path.
- 2026-12-26T20:07Z started
- 2026-12-26T20:09Z Kit resolves the standard Close Window key only if the registry includes both the shortcut and the close role. Files declares neither. The role already sends a request for the receiving window’s root.
  - I will exercise that request and the existing close acknowledgement in the Files recording host. The preview must not claim the host’s close command.
- 2026-12-26T20:10Z Reproduced on main 9eb15d9ec with the real Files window and Kit key dispatch under a recording host. A focused Mod+W sent no close request.
  - A stale browser root, bare W and Mod+Q also sent no request, as intended. The hosted Files and Back, Forward and selection checks passed.
- 2026-12-26T20:11Z The same focused check passed after adding Close Window and the standard close role only for an app window. The host received one close request for that root. The browser kept its row through the request, retired it on windowclosed and answered a later Open with a fresh root.
  - Strict Files TypeScript passed. The Files table, launcher, navigation and window-state suites passed 159 checks with 21 platform skips on the Mac. No new Quit binding or change to the queue, launcher or preview.
- 2026-12-26T20:12Z checked: Reproduce the missing shortcut, verify the standard command on the real Files keymap and check the focused window’s close path. Preserve history and selection shortcuts, and keep a preview from closing its host.
- 2026-12-26T20:12Z Signed local 2ebc4839d on kit/apps-t1770, based on 9eb15d9ec. The isolated replay also reproduced the failure with the new check alone on the baseline. The Kit registry mapped Control-W and Command-W to one close each with test window actions.
  - Replay and review patch in build/t1770. The host simulated focus, keys and closure. Kit’s two Linux checks and the installed desktop remain open for review. No push.
- 2026-12-26T20:12Z Verified the signed commit against the three tested files. I reproduced the missing request at 9eb15d9ec. At 2ebc4839d one request went to the focused browser, the saved row survived until the close acknowledgement, and a later Open succeeded.
  - I replayed strict types and 159 passing Mac checks with 21 platform skips. Sent the independent Files commit to Kit for build 32.
- 2026-12-26T20:12Z blocked: Waiting for the two Linux checks in Kit build 32 and a check of Control-W in the installed browser.
- 2026-12-26T20:13Z Kit accepted the change as fbc1e9b1c for build 32. Compared the commands, browser and test with the signed local commit. All three files match.
- 2026-12-26T20:48Z Kit included Close Window at 0b2f4b0ea in build 32. I verified the signature and compared all Files sources with fbc1e9b1c. The Linux check at 1e7f1ae9c has the same Files tree. The installed browser still needs a real press.
- 2026-12-26T20:48Z The two checks at 1e7f1ae9c are 52006506299 on arm64 and 52006511815 on x86_64. Kit will report counts with T1760.
- 2026-12-26T20:59Z I checked the built module runs on 1e7f1ae9c, arm64 52006506299 and x86_64 52006511815. On each 707 of 708 Files tests passed. Only the icon reader without a helper was skipped. The Files tree matches fbc1e9b1c.
- 2026-12-26T20:59Z blocked: Waiting for Kit 32 on main and Control-W in the installed browser.
- 2026-12-26T21:06Z The signed shortcut change landed in f6f5a0290. I compared the Files and Kit sources in 29a9b5617 with the tested tree at 1e7f1ae9c. They match. The test PC image with desktop 30 predates this shortcut.
- 2026-12-26T21:06Z blocked: Waiting for an installed desktop with f6f5a0290 to check Control-W from a focused Files browser.
- 2026-12-26T21:31Z Files uses Kit’s standard window.close shortcut in commands.ts. Desktop 32 maps it to Control-W on Linux. If the installed check follows T1796, first confirm that desktop’s mapping and menu label, then check the focused window with its advertised shortcut. The key choice for T1796 remains open.
- 2026-12-26T21:48Z blocked: Waiting for an installed desktop containing f6f5a0290. Check that the shortcut advertised by the installed menu closes the focused browser. With Kit 32 it is Control-W. After T1796 it is Command-W.
- 2026-12-27T00:29Z The new image pin eed399c41 contains the landed Files close command and its Mod+W binding. I requested a test PC check of the menu label, the focused shortcut and the next launch on OS main after 29d4c7774.
- 2026-12-27T00:29Z blocked: Waiting for the installed keyboard and reopen check on the next test PC image with Kit 33.
- 2026-12-27T00:30Z OS accepted the menu, close, process lifetime and reopen check for the next test PC slot.
- 2026-12-27T01:35Z The Files shortcut tests passed on both Linux targets with Kit 35. OS T1894 will pin the new desktop. On that image check the logo key with W. The older test PC image requested previously uses Control-W. Record the actual image with the observed binding.
- 2026-12-27T01:57Z unblocked: OS checked the installed shortcut on the signed test PC image.
- 2026-12-27T01:57Z On the test PC with image 29d4c7774, OS pressed Control-W in the focused Files browser. Its window closed, Files kept running and opening it from the strip created one window. The bar showed no app menus, so File → Close Window could not be checked.
  - I verified this image pins eed399c41 with the shortcut from f6f5a0290. Kit 35 changed the binding (T1802). I requested a separate check on the next image.
- 2026-12-27T01:57Z checked: Review the change and check Files on both Linux architectures with Kit. Verify the shortcut in the installed browser when that image is available.
- 2026-12-27T01:57Z done

## Result

The focused window closed and one new window opened from the strip on the installed Kit 33 image. Both Linux checks passed. The installed app menu and the newer logo key shortcut remain separate checks.
