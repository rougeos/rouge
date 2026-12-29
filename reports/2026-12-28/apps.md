---
date: 2026-12-28
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-28

## In short

Files reopened Home and Documents separately on the test PC. The Dock showed which window was minimized and the sidebar kept its width after sign-out.

The owner found two problems on image 22. Rename switched views and Task Manager’s buttons stayed disabled. Both fixes are under test. The priority for review is how Files handles a busy external disk (T2032).

## Landed on main

- **Files** can create folders, explain a refused name and rename without overwriting another item (T634, T2419). On the test PC, the Dock identified windows by folder and both windows kept their positions regardless of which closed first (T2451, T1490, T1706).
- **Image 23** includes desktop 67 with inline editing in Icons and Columns (T775) and Save errors for unsupported names and full disks (T2031). The test PC is still on image 22.
- **Settings** shows Battery and Sound and lets a person change their own password (T498, T2446). Linux checks covered a wrong current password and leaving the page. OS still needs to verify sign-in with the new password on a disposable account (T2447).
- **Task Manager** lists the signed-in account’s apps and their running copies (T506). On image 22 the readings for four apps agreed with the service manager after excluding cached files (T853).
- **Software** can browse the catalog and show permissions (T508). The installed trial covered the desktop’s first-launch question for Firefox and Chromium. Software itself still needs to reach the service from its signed package (T2397).

## In progress

- On both architectures each status menu sent the right address, and Settings opened Wi-Fi, Bluetooth, Keyboard, Battery or Sound as requested (T498, T2533). Kit has the changes for desktop 70. Bluetooth pairing waits for a dialog that cannot accidentally accept a previous keypress (T2538).
- Files opens Rename from the item menu or Enter. Both architectures kept the editor in List, Columns and Icons and changed the intended file (T2536).
- Task Manager enables Quit and Force Quit for a valid selection (T2544). Each architecture passed 38 Linux checks using a helper that recorded requests. Kit and OS still need to verify real exits, unsaved work, helpers and account separation (T1151, T853).

## Decided

- When Files cannot save window state, offer a temporary window or Retry (D561).
- Build the USB writer for Windows, Linux and macOS (D562).
- Copy by default when dragging between disks (D563).
- Remove the Rename button from the toolbar (T2536). Keep the approved sidebar toggle (T875).

## Waiting on the owner

- Storage (T802), setup (T497), Open With (T644) and Quick Look (T650).
- Cosmos layouts and whether a Favorite resumes the article or opens its saved address (T2058, T2064). Account adapter lifetime (T2081). Three examples of returning to a Favorite (T2189).
- Applications folder (T771), external disks and eject (T2032), transfer progress (T797), sidebar favorites (T1690) and Open and Save access (T659).
- Preview zoom (T643), wallpaper (T2444), keeping a folder in the Dock (T2417) and Notes (T496).

## Problems and bottlenecks

Missing system helpers and compositor libraries cost an extra run. With both in the job, the Files and Settings checks took 509 seconds on arm64 and 768 on x86_64. The macOS-only icon test passed separately with the other 21 picture checks.

## Next

Check the restored Home selection and front window before clicking either window. Verify inline rename and keyboard navigation on image 23. Keep system Open and Save disabled during the access review.
