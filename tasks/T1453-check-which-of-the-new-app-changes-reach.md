---
id: T1453
title: Check which of the new app changes reach the installed entry points
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T12:51Z
parent: T118
---

## Goal

Compare each app’s real start path in the tested image, current main and the two Files candidates. Identify which changes will actually be used at launch and what still awaits a window, service or design decision.

## Done when

- [x] Trace the modules used by the shipped entry points, confirm imported behavior rather than assuming all tested controllers are mounted, and distinguish simulated input from a real launch.
- [x] Identify the next useful image change for OS and Kit. Check the earlier review against the new findings and keep the design queue intact.

## Log

- 2026-12-24T12:47Z started
- 2026-12-24T12:48Z The image recipe in main still pins Files to 6dd6c9db3. The sealed TEST guest 0f501fc3e pins 076c9059f. I am comparing both with main and the pending Files branches using the actual production entry src/main.tsx.
- 2026-12-24T12:49Z I rebuilt the production Files entry on both OS pins, main at 6f1f9640f and the two candidates at 080c3257c and 54f07c753. For each the command output matched the build with module accounting enabled. The last two bundles are identical. The removal change has no effect in the shipped browser without its controller.
- 2026-12-24T12:51Z All five builds include 21 Files modules with emitted bytes. The active Home window connects a directory row and the Open command to useNavigation. It reads through the same cache as the table. The dialog factory and transfer queue are bundled, but main.tsx does not attach the chooser or mount progress, Trash or app management.
  - I rebuilt main with just files.tsx and useNavigation.ts from T1435. That left a byte difference due to readThumbnail in FolderCache. Including that third file reproduced both candidate bundles exactly. The only new connected action is the guard on opening a folder from an obsolete listing.
- 2026-12-24T12:51Z The earlier T854 review of Open With and transfer controls remains relevant to their previews. The shipped browser cannot yet display those actions. The reviewed Store, Settings and Task Manager controllers have no standalone installed window in these recipes. T1419 and T1436 cover Preview separately.
- 2026-12-24T12:51Z checked: Trace the modules used by the shipped entry points, confirm imported behavior rather than assuming all tested controllers are mounted, and distinguish simulated input from a real launch.
- 2026-12-24T12:51Z checked: Identify the next useful image change for OS and Kit. Check the earlier review against the new findings and keep the design queue intact.
- 2026-12-24T12:51Z done

## Result

Files is the installed app among the five application workspaces. Only its read-only Home browser is connected. Both pending builds reproduced byte for byte from the same three changed Files sources. The active Open command will use the new folder check. The chooser, transfer windows, thumbnail store and app removal still need integration.
