---
date: 2026-12-30
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-30

## In short

On the test PC, Cosmos went Back and recovered from a bad address. One press in Software installed Text Editor in 20 seconds. An edit to an existing document survived removing the running app.

For development on the MacBook Air, the most useful review is Terminal’s focused pane in T507. In the restored session, check the yellow outline in light mode.

## Landed on main

- **Cosmos and Software** are in image 33 with desktop 81 (T503, T851). Cosmos keeps a failed address ready to edit. Software can install and remove apps for the current account. Save dialogs for new documents are still off (T659).
- **Notes** keeps a rejected edit through Close and Quit. Retry saved once and Save a Copy preserved the newer original on both Linux architectures (T970, T978).
- **Task Manager** explains when Quit closes an app’s windows and leaves it ready in the background (T506). This and Notes landed with desktop 82. Both still need installed checks.
- **Files** opened Downloads from the dock without disturbing the selection in Home. Ctrl-Q closed both windows, cleared the dock indicator and let Files reopen at Home on the x86_64 test image (T2760). The Air check remains.

## In progress

- In the Cosmos branch, Quit worked in the address field on both Linux architectures. With the page focused, it received Ctrl-Q and Command-Q and the browser stayed open. Kit took the fix for desktop 84 (T503, T2852).
- The PC showed a refusal before the person could answer a question about files. The Software fix passed 283 tests on each architecture (T851). OS is checking bundled app names (T2851). Kit tracks the missing dock icon after removal (T2850).
- The Files upgrade kept the selected item on both processors. The older app showed an update warning and left the database and backup intact (T1678). Installed crash recovery still needs desktop 83.
- Apps is holding the transfer changes for T1689. Preview and Files are waiting for Kit’s shared PDF view in desktop 84 (T643, T2849).

## Decided

The owner approved space for a small database write on a full disk (D486), the 13 pt transfer rows (T797) and fitting a new Preview window to the first PDF page (D542). Apps show their menus without a permission question (D489).

## Waiting on the owner

- T802 storage gauge, T2058 Cosmos window, T2064 return to the article or the saved front page.
- T771 app removal warning, T2417 dock menu wording, T2370 temporary Files window, T504 video player.
- T2669 external folder choice, T2726 editor links, T2758 icon size, T2757 Wi-Fi address, T2759 inline folder naming.
- T1689 interrupted transfers, T497 location explanation, T508 permission cards, T650 Peek background.
- T507 Terminal outline, T644 Open With icons, T1690 Favorites menu, T2444 picture menu.

## Problems and bottlenecks

- When the dock couldn’t open a folder, Home still lacked keyboard focus after 4.62 seconds. Focus returned by 6.55 seconds while access was still denied. Kit has the example (T2848).
- Building the module and compositor took 270 of 468 seconds in the x86_64 Files check. Reuse Kit’s builds when available. The arm64 check reused both and took 139 seconds.

## Next

Check the installed browser and its page isolation together on the Air before using accounts. Open a shell in the chosen development environment, repeat the Files dock checks and verify Software’s installation and first launch. Repeat X11 Quit on image 34 (T2544).
