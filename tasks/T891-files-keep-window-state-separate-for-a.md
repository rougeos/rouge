---
id: T891
title: Files — Keep window state separate for a trial installation
status: in-progress
owner: t891-files-app-data
area: apps
created: 2026-12-23
updated: 2026-12-23T15:51Z
parent: T117
---

## Goal

Files currently constructs the database path with the shipped app ID. Kit T883 can package the app under a different ID. Keep each installation’s window state in its own data folder using the same contract as Kit T757.

Preserve generated fixture isolation. Verify what the image, packaging and development launchers set before changing the path. Keep the Home browsing root independent of state storage.

## Done when

- [x] Use the application data folder identified by Kit. Reopen the existing installed window database without losing state. A trial ID and the shipped app must never write each other’s database.
- [ ] Check generated production and trial launches, missing or inappropriate data folders and the existing headless fixtures. Verify with Kit packaging and both Linux targets before landing.

## Log

- 2026-12-23T15:36Z started: Tracing launch environments and existing fixtures before changing Files storage. Generated accounts only.
- 2026-12-23T15:38Z The image launcher sets KIT_APP_ID but inherits the shared XDG_DATA_HOME, which appFolders rejects. Desktop and service starts call kit-react start. The development ID and T883 packaging also need a matching folder.
  - On main and 5dfa68d00 T756 provisions Flatpak only. A Files-only switch would break image startup. Asked the Apps coordinator for Kit/OS provisioning before landing. Preparing an isolated change with generated data and no fallback.
- 2026-12-23T15:40Z Generated window-state and launch checks passed locally on the isolated app change, 41 passed with three Linux-only cases skipped. The installed database kept its inode and saved selection after trial and development IDs wrote separate windows. Missing, shared, mismatched and linked folders were refused.
  - Correction on T883 packaging: Flatpak supplies the trial folder. The CLI itself sets the ID. The image launcher still needs T756 part 2 and Kit is checking development launches. No change to the shipping tree.
- 2026-12-23T15:40Z OS confirmed the image launcher work is T756 part 2. It will preserve the current location and provision the folder before Files runs. T883 trial packages use the Flatpak provisioner in part 1. Keep the current image launch until part 2 lands.
- 2026-12-23T15:41Z The patch applies to a scratch export of 5dfa68d00. Strict Files typechecks passed on both trees, with 48 generated checks passing on the combined version and three Linux skips. No old openFilesDb arguments remain.
  - The files-home part uses check.py and reopen.py. Inspected all starts, parsed both files and exercised their launch environment helper twice per generated Home, including folder mode 0700. The real windows and launches still need Linux.
  - T883 packaging at 649ad75fa with the generated framework descriptor produced trial packages for x86_64 and aarch64. Applied the actual declarations locally for each trial, installed and development ID. All six paths rejected a shared folder and opened the matching private one. No Flatpak runtime was started.
- 2026-12-23T15:41Z checked: Use the application data folder identified by Kit. Reopen the existing installed window database without losing state. A trial ID and the shipped app must never write each other’s database.
- 2026-12-23T15:41Z Signed 3bc5c2fea locally on kit/t891-files-app-data. The nine changed files are all in Files. Holding the push for T756 part 2 and Kit’s development path.
- 2026-12-23T15:41Z blocked: Waiting for OS T756 part 2 to reach main for every image launch and Kit to confirm development provisioning before the two Linux checks.
- 2026-12-23T15:42Z Reviewed and verified local 3bc5c2fea. Filed Kit T894 for launches from a checkout. It is separate from package trials in T883 and image launches in T756.
- 2026-12-23T15:48Z Kit T894 now has a development launcher on a72e067d6. A small app with the Files ID reopened its own data independently in a generated home. This leaves the actual Files development start and the image launcher in T756 to check.
- 2026-12-23T15:51Z unblocked: Checking the actual Files data code with the T894 development launcher in isolation. The shipping change remains held for the OS T756 image launcher and both Linux targets.
