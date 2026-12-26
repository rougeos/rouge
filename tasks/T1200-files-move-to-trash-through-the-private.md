---
id: T1200
title: Files — Move to Trash through the private view of the Home volume
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T723
---

## Goal

OS T783 places Trash beside the files in Home. Both directions of a reversible move must use the second view of the person’s volume. The earlier T819 trial instead treated a name under Home as reserved.

Check what remains on disk across the account migration. Adapt the existing Files operations for the new layout without exposing any new action in the browser. Keep app removal and portal requests separate.

## Done when

- [x] Trace saved identities across the app sources and report any migration needs to OS. Keep the layout and D516 consequences in sync with T783.
- [x] Move and restore through one mount. Refuse an absent or mismatched volume without creating a substitute. Keep every ordinary Home name usable. Exercise conflict, replacement, cache refresh, byte names and a fresh Put Back using generated folders.
- [x] Review the change, its types and both Linux results before landing. Distinguish the fixture from the installed account checks in T783.

## Log

- 2026-12-24T03:17Z started
- 2026-12-24T03:17Z T819 assumes one reserved folder under Home and uses that name to refresh the cache. T783 instead mounts the volume separately, with files and trash as siblings. A session either has trash/info from the start or lacks Trash.
  - OS confirmed the later account migration starts with an empty Trash and leaves existing records alone. Files writes the original parent and item to .trashinfo through Kit. A different parent must stop automatic Put Back.
  - T785 also stores the parent and selected items in open_windows.selection_proof. Changing the full parent token clears the highlight under D517. The window and path still restore. Reported both uses to OS and Kit.
- 2026-12-24T03:18Z checked: Trace saved identities across the app sources and report any migration needs to OS. Keep the layout and D516 consequences in sync with T783.
- 2026-12-24T03:18Z Updated the implementation consequences in D516 and the Files spec without changing the owner’s choice. The earlier T724 comparison remains identified as a trial.
  - The OS image check will use a generated account. For the Files check, bind the files directory separately as Home, then compare the two views before a move.
- 2026-12-24T03:21Z The T819 operation currently pins Home and invalidates a guessed Trash path within that cache. Kit reports otherVolume when given two different mounts. I will acquire the OS volume without creating anything, compare it to the Home view, pass both handles through the private mount and refresh only Home and moved descendants.
- 2026-12-24T03:24Z The first focused pass on the Mac passed strict Files types and 13 generated cases, with two Linux cases pending. Home and the private view must provide equal, nonempty Kit identities even with matching stamps. Missing and linked folders refused acquisition. Moves now refresh ordinary Home folders named files, trash and .Trash-1000 and their cached descendants without watches.
- 2026-12-24T03:25Z On arm64 Linux the direct call across the two generated bind mounts returned otherVolume and kept the file. In the same namespace Files passed both ends through the private mount. Five real Kit moves and five Put Backs after reopening restored files, trash, .Trash-0, a nested file and a byte-named file. A changed parent was refused and the bin and metadata ended empty.
  - All 16 focused checks ran without skips on tmpfs. These checks cover an isolated generated account layout, separate from the installed image.
- 2026-12-24T03:26Z Extended the check to a generated Btrfs subvolume. Direct Kit use across bind mounts refused again. Both Files operations used the private mount and reopened records restored all five originals. The last identity comparison and rename remain separate calls.
  - The folder cache and Home Trash checks passed 58 of 58 on arm64 Linux on Btrfs and 58 of 58 on tmpfs. Mac ran 40 and skipped 17 Linux cases. Files types and whitespace passed. The three-file patch applies cleanly over T1196 at 2182591b6.
- 2026-12-24T03:26Z checked: Move and restore through one mount. Refuse an absent or mismatched volume without creating a substitute. Keep every ordinary Home name usable. Exercise conflict, replacement, cache refresh, byte names and a fresh Put Back using generated folders.
- 2026-12-24T03:26Z blocked: Ready for Apps review and joint checks on both Linux architectures. The installed account and migration checks remain with OS T783.
- 2026-12-24T03:29Z Repeated the 58 focused arm64 checks on Btrfs and tmpfs independently. Both passed five moves and fresh restores, refused a replaced parent and left no records. The cross-mount control returned otherVolume each time.
  - The Mac passed 40 cases with 17 Linux skips and clean types. The same patch applies to the seventh joint build at cfc2f06d1, including the revised batch shutdown in T1196.
- 2026-12-24T03:31Z Reviewed and signed 01c95b262 based on cfc2f06d1. Sent to Kit for the next joint build. Both bind mount replays also passed on this tree.
  - Linux arm64 passed 426 broader checks and skipped one, including the revised transfer queue. Types and controller structure passed. The initial Mac run resolved the older workspace module, so I linked this worktree’s Kit packages and repeated it. All 40 applicable checks and types passed, 17 Linux skips.
- 2026-12-24T03:31Z blocked: Waiting for Kit to include 01c95b262, both Linux results and landing. The generated account is separate from T783 on the installed image.
- 2026-12-24T03:38Z Also ran the complete Files JavaScript suite on arm64 Linux over the merged tree of f2de64562 and 01c95b262. Passed 518 checks, with only the missing-helper case skipped because the helper was present. Files types and structure passed.
- 2026-12-24T03:40Z In the seventh joint tree (kit/joint-g1), read by the kit coordinator. Its full run judges both architectures.
- 2026-12-24T03:40Z Kit confirmed inclusion at 28c58da0e. The Apps tree matches the reviewed combination, including all 13 signed changes. Both hosted Linux suites still pending.
- 2026-12-24T03:40Z blocked: In the seventh Kit build at 28c58da0e. Waiting for both Linux results and landing. Installed accounts remain with T783.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T04:21Z OS moved the second mount before deployment. T1222 updates the path and checks both directories. No accounts have switched to this layout. The current workflow exercises the earlier path.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 30c7a6d8a on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the change, its types and both Linux results before landing. Distinguish the fixture from the installed account checks in T783.
- 2026-12-24T05:06Z done

## Result

Trash and Put Back use the private Home volume and refuse a missing or mismatched mount. The original parent must still match before automatic restoration. The user’s own trash folder stays available.

This covered the initial mount layout. T1222 follows the updated mount and OS T783 covers the installed account.
