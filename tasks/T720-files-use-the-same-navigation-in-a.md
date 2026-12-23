---
id: T720
title: Files — Use the same navigation in a browser and two file dialogs
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:13Z
parent: T659
---

## Goal

Share the existing Back, Forward, enclosing folder and search behavior through an app controller. Keep each visit history local to its browser or dialog. Use the current browser state and the T707 request model.

Do not change the visible design or add persistence. Desktop visits must continue to respect newer local choices. A Save name belongs to the request even while moving through folders.

## Done when

- [x] Exercise two dialogs and one ordinary browser concurrently. Verify Back, Forward, a new visit, enclosing folders and search with exact names and independent selection.
- [x] Cancel one request during a visit. Keep the other request and the saved browser row intact. Check the browser’s desktop visit path and retain existing behavior.
- [x] Review the common controller with the main browser and the two generated requests. Land after the relevant hosted checks. Keep T659’s visible interaction separate.

## Log

- 2026-12-23T10:24Z started: Extracting existing browser navigation into a controller for one ordinary window and two independent T707 requests. Checking desktop handoff and newer choices with generated folders.
- 2026-12-23T10:24Z The desktop already guards each prepared folder by its current stored window snapshot. The new hook will also scope the supplied callback to one committed view. A dialog uses only its own current snapshot and request update method.
- 2026-12-23T10:26Z Files now passes its existing view controller to the shared hook. The toolbar, folder filtering and table remain unchanged. One callback applies a desktop request to its committed view and becomes inactive on a later selection, search, visit or unmount.
  - Typecheck and the existing Files suite pass in the detached Kit copy. Adding focused checks of actual desktop handoff and concurrent dialogs.
- 2026-12-23T10:27Z A stale Back callback from an earlier selection changed the saved browser path and selection in the initial extraction. Added a committed-visit check for Back, Forward, parent, search and new visits.
  - The five applicable focused macOS cases now pass. They include the real Files launch and SQLite path with a controlled view, cancellation during an Open visit, independent Save draft, and a single-use desktop callback. Linux also checks a byte key beside a literal escape.
- 2026-12-23T10:30Z The first Linux run used its deadline while waiting for the shared lock and stopped during the suite. I will repeat the full set after the new same-turn checks.
- 2026-12-23T10:31Z Both additional cases reproduced before React committed. A rejected visit added a Back entry after a Save edit, and Back overwrote a newer browser selection. Navigation now compares the source snapshot immediately before changing path, history or search.
- 2026-12-23T10:32Z Signed local 1c6cc68d1 on kit/t720-files-navigation. Typecheck and 67 of 79 macOS cases pass against isolated Kit dd484193a. Twelve platform checks skipped. Both same-turn cases now preserve history, search and the newer choice.
  - No merge conflicts against T711, T713, T715, T716 or current main in individual tree checks. Waiting on Linux arm64 under the shared lock.
- 2026-12-23T10:33Z Reviewed 1c6cc68d1 against the two additional same-turn failures. Both now pass on macOS. The controller reads the window or dialog’s current snapshot before changing history, selection or search. The rest of the local Mac suite passed with twelve platform skips. The Linux rerun and shared verification remain.
- 2026-12-23T10:33Z Read the completed Linux arm64 rerun. 75 passed with four native skips. Both same-turn regressions passed, as did the desktop delivery check and the enclosing folder with exact byte names. Clean individual merges against T709 and T715 with T716.
- 2026-12-23T10:33Z blocked: Reviewed 1c6cc68d1. Awaiting T706 and T707 plus a shared workflow on both architectures. T725 continues separately.
- 2026-12-23T10:33Z Linux arm64 finished in 8.55 seconds after the lock wait. All eight navigation cases passed, with 75 of 79 checks passing overall. Four native checks remain with the hosted run. The exact byte key survived enclosing folder and Back beside a literal escape.
- 2026-12-23T10:33Z checked: Exercise two dialogs and one ordinary browser concurrently. Verify Back, Forward, a new visit, enclosing folders and search with exact names and independent selection.
- 2026-12-23T10:33Z checked: Cancel one request during a visit. Keep the other request and the saved browser row intact. Check the browser’s desktop visit path and retain existing behavior.
- 2026-12-23T10:33Z blocked: Ready for Apps review and the joint hosted checks with Kit.
- 2026-12-23T10:34Z blocked: Reviewed all eight navigation cases on Linux. Local signed 485a8794c combines the approved code with T709. Awaiting T706 and T707 on main and Kit’s T102 workflow before landing.
- 2026-12-23T11:18Z blocked: Kit and Files are running together in 51318282845 on 7dd7e526d. The Files tree matches the reviewed branch. Awaiting the results for both Linux architectures and Kit T102 on main.
- 2026-12-23T12:15Z blocked: Workflow 51318282845 at 7dd7e526d passed 92 Files cases on each Linux architecture. Waiting only for Kit T102 on main before landing the reviewed Files work.
- 2026-12-23T13:12Z checked: Review the common controller with the main browser and the two generated requests. Land after the relevant hosted checks. Keep T659’s visible interaction separate.
- 2026-12-23T13:13Z done

## Result

Landed the common navigation controller in 3a82ed5f3. Browser, Open and Save share folder reads while keeping separate selection, search and history. Both Linux architectures passed the generated navigation cases.

T659 covers the visible file dialogs.
