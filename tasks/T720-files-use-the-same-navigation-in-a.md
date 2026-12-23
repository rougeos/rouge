---
id: T720
title: Files — Use the same navigation in a browser and two file dialogs
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:33Z
parent: T659
---

## Goal

Share the existing Back, Forward, enclosing folder and search behavior through an app controller. Keep each visit history local to its browser or dialog. Use the current browser state and the T707 request model.

Do not change the visible design or add persistence. Desktop visits must continue to respect newer local choices. A Save name belongs to the request even while moving through folders.

## Done when

- [ ] Exercise two dialogs and one ordinary browser concurrently. Verify Back, Forward, a new visit, enclosing folders and search with exact names and independent selection.
- [ ] Cancel one request during a visit. Keep the other request and the saved browser row intact. Check the browser’s desktop visit path and retain existing behavior.
- [ ] Review the common controller with the main browser and the two generated requests. Land after the relevant hosted checks. Keep T659’s visible interaction separate.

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
