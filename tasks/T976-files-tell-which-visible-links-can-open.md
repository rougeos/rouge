---
id: T976
title: Files — Tell which visible links can open a folder inside Home
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
parent: T943
---

## Goal

In an Open dialog, show a link to a file as disabled. A link to a folder lets a person enter that folder and see its real location. The table exposes visible keys and activation. Files knows a row is a link but has no target information.

Agree with Apps which layer can resolve a small set of displayed links asynchronously. Test a link to Projects beside a regular file link, a broken link and an unreadable folder. A link may change between display and activation. Preserve the exact keys and the existing rules for file operations and grants.

## Done when

- [x] Agree on the smallest interface and its owner with Apps. Cover visible links first, cancellation on leaving, unavailable or changed results, and checking the actual destination again when entering.
- [x] Record the supported scope and evidence for T943 and T935. Keep the first folder listing independent of link resolution. A link itself must never become the answer to a file request.

## Log

- 2026-12-23T18:55Z assigned: t641-rename
- 2026-12-23T18:56Z started
- 2026-12-23T18:57Z Read the task, the apps' trial (T943) and what the core has for reads that never return (kit_core::stuck). The interface is proposed to Apps and the kit coordinator: linkedFolders in @rouge-kit/fs, one answer a name (a folder inside Home with its real place, other, missing, unknown, invalidName).
  - The look goes name by name without a following open, and opens nothing outside Home but the folders above it. So a link to a dead disk elsewhere touches no disk.
  - A mount that hangs holds one look, for 2 s at most for the caller; the other names on it answer unknown at once.
  - The core is begun meanwhile, on kit/base-d3.
- 2026-12-23T19:07Z The interface is settled with Apps and the kit coordinator, as proposed: linkedFolders(directory, names, { within, signal }) in @rouge-kit/fs, at most 256 names a call.
  - Written on kit/t976-linked-folders (a2b197505, from kit/base-d3): the core's look, the native binding, the package's function, README, change note and checks.
  - The way is walked name by name with O_PATH, so no link is followed by the kernel and nothing outside Home is asked but the folders above it.
  - The checks compare 400 made-up links with the kernel's own walk, in the temporary folder and the memory file system.
  - A mount that hangs is checked twice: with /proc held by the check itself, and with a real one that fs-volumes.sh makes (a file system whose program never answers). The second needs the runner itself, as btrfs and ext4 do.
  - A hosted job on x86_64 is started: types, the file checks, eight faults put in on purpose, the native module, the package's tests, and how long an answer takes.
- 2026-12-23T19:19Z The first hosted job (gh-51414718623, x86_64, a2b197505) ended red, for two reasons.
  - The file checks: 101 of 102 pass, on the container's overlay and on ext4, the disk that does not answer among them. The one that fails is the comparison with the kernel's walk. No answer differed from the kernel's: too few of its made-up links led to a folder (14 of 200), and it asks for more. The mix is changed.
  - The native module did not build, and my job did not print why. The next one prints it.
  - So the faults, the repeats and the package's tests have not run yet. A second job is started on the new head.
- 2026-12-23T19:21Z The native module's error was found by the Apps coordinator's own trial: a call that the binding crate has a second of. Fixed at 11e5824d8.
  - The second job was stopped, since it had the same fault. The third, gh-51417640317, runs on the fixed head and builds the module first.
- 2026-12-23T19:31Z The job gh-51417640317 on x86_64, at 11e5824d8: all checks pass, and one of eight faults was not caught.
  - Types, the native module, 102 file checks on the container's overlay and again on ext4, 20 repeats of the links' own checks, and the package's 66 tests, none skipped.
  - Seven faults put in on purpose were caught. The eighth, looking into a folder outside Home on a way that comes back, was not. A check for it is added (e3786ad42), with a line in the README.
  - Time for an answer, all in the system's memory: 1 link 0.16 ms, 24 links 0.98 ms, 256 links 9.74 ms (medians of 101).
  - The Apps coordinator's joint trial with Files passed its 61 checks on arm64 at 11e5824d8.
  - A short job on arm64 runs the file checks and that fault on the new head: gh-51419590315.
- 2026-12-23T19:34Z Handed to the kit coordinator at e3786ad42. The arm64 job gh-51419590315 is green: 102 file checks on the overlay and on ext4, 20 repeats, and the fault that had slipped through is caught.
  - Not run yet: btrfs, and a mount that really hangs. Both need fs-volumes.sh on a kit run's runner, and its new part has never run. Asked whether I start that run or tree E's does.
- 2026-12-23T19:36Z The kit coordinator agreed to one kit run of the branch first, for fs-volumes.sh: btrfs, ext4 on a volume of its own, and the mount that never answers. Run 51420493136 is started at e3786ad42 (arm64 and macOS).
- 2026-12-23T20:09Z The kit run 51420493136 at e3786ad42 is red on two lines, one of them mine.
  - A real mount that never answers is judged for the first time, on btrfs and on ext4: the links into it are 'unknown', the others are told, and a second call takes 1.1 ms.
  - Failed, mine: the other check of a hanging disk, on both volumes. It has passed wherever the real mount was not there. Both checks measure a wait, calls take turns, and side by side they measure each other's. This is a reading of the times, not yet proven: the log had cut the message off.
  - They are kept apart now, and fs-volumes.sh prints why a check failed (7c127dfa4). The job gh-51427168114 makes the failure again without that change, and runs with it.
  - Failed, not mine: kept-size on macOS, repaired on main since.
  - Everything else is green on arm64 and macOS.
- 2026-12-23T20:14Z The failed check is explained and repaired; the operation's own code did not change.
  - Two checks each measure the two seconds that a hanging mount is waited for. Calls take turns, so side by side they measured each other's wait. In gh-51427168114, 8 of 15 runs pass without the repair and 15 of 15 with it.
  - The change is now one commit on main 8297f3d5e: kit/e-linked-folders at 408b0e57a, in place of kit/t976-linked-folders.
  - A kit run is started on it, for the unit stage and fs-volumes.sh, as the kit coordinator asked.
- 2026-12-23T20:48Z The kit run 51428098620 is green at 408b0e57a (kit/e-linked-folders), on arm64 and macOS. x86_64 was not part of it; the same code passed there in gh-51417640317.
  - fs-volumes.sh: 102 of 102 file checks on btrfs and on ext4. A real mount that never answers holds the first call for 2.0 s and the second for 1.6 ms or less. The script takes 28 s.
  - The supported scope, for T943 and T935:
  - Linux, on every file system. On macOS every answer is 'unknown'.
  - Checked on btrfs, ext4, the memory file system and a container's overlay.
  - The listing never waits: the call has a thread of its own, and the app asks after it has shown the folder.
  - A link is never the answer to a file request. The call opens nothing for the app, and gives the real place of folders only.
  - Not checked: a network share, an automatic mount that is not mounted yet, and a folder that is hidden under a later mount.
- 2026-12-23T20:48Z checked: Agree on the smallest interface and its owner with Apps. Cover visible links first, cancellation on leaving, unavailable or changed results, and checking the actual destination again when entering.
- 2026-12-23T20:48Z checked: Record the supported scope and evidence for T943 and T935. Keep the first folder listing independent of link resolution. A link itself must never become the answer to a file request.
- 2026-12-23T22:28Z My part is done and in the joint tree (408b0e57a). Nothing is being worked on here: it waits for that tree to land on main, and the coordinator then marks it done.
- 2026-12-23T22:44Z done

## Result

On main in bb26e73c7; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
