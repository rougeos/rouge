---
id: T2158
title: Files — Check a held selection from choice to transfer on Linux
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T18:25Z
parent: T2031
---

## Goal

Try the Kit T2037 example through Files with real Linux files in a disposable directory. A later file with the same name must never receive the earlier choice.

Use the queue and producer from the Files trials. Distinguish a check on a local file system from removable media, an installed browser and a real eject.

## Done when

- [x] A selected file reaches the native transfer unchanged. Replacing it under the same name before dispatch leaves the replacement and target untouched.
- [x] Check that the hold ends on success and refusal. Give Kit a repeatable example with the actual file system, any limits and the result.

## Log

- 2026-12-27T18:18Z started
- 2026-12-27T18:20Z The local Linux add-ons I found predate holdEntries. Both guests see the shared checkout on FUSE, where Kit cannot hold the item.
  - Preparing a bounded check for an already built Kit module on the T2045 branch, using a disposable memory file system on Linux.
- 2026-12-27T18:23Z Prepared a three-case Linux trial with unchanged Kit imports and the previous Files selection, queue and producer.
  - One file stays put. Another is replaced before the producer starts, and a third immediately before Kit gets the held item. Each case checks both parents and the file for release before the volume sweep.
  - The command is with the coordinator for review. No hosted work has started.
- 2026-12-27T18:23Z Offline assembly matched all five earlier Files sources byte for byte. Shell and Node syntax passed.
  - After review I started gh-52151916231 on arm64 at 9926cab1c. Kit found matching modules from 52142708211. The command compiles nothing. One background reader handles the result. Allowing the usual two minutes plus ten, until 18:36 UTC.
- 2026-12-27T18:24Z checked: A selected file reaches the native transfer unchanged. Replacing it under the same name before dispatch leaves the replacement and target untouched.
- 2026-12-27T18:24Z Hosted arm64 trial gh-52151916231 passed with the existing native module from 52142708211. Preparation took 37 seconds and the command took one.
  - Linux tmpfs copied the unchanged file. Both equal-length replacements returned otherItem, once before the producer ran and once after its final comparison. The replacement was intact and the destination remained empty and unchanged.
  - All three held items answered released before the volume sweep in each case. Trial descriptors went from three to six to three and finally zero. These were two folders on one local volume, without an installed browser or removable drive.
- 2026-12-27T18:25Z I handed the coordinator the repeatable Kit example and the three recorded answers for T2037. The public workflow summary of gh-52151916231 includes the complete command.
  - The late replacement is made on destination access check six in this producer. Recheck the order before using it on a different producer. No claim about FAT, exFAT or eject follows from tmpfs.
- 2026-12-27T18:25Z checked: Check that the hold ends on success and refusal. Give Kit a repeatable example with the actual file system, any limits and the result.
- 2026-12-27T18:25Z I read the exact command, the revision and the three answers from gh-52151916231. The source swap on the sixth destination access reading is after the last item comparison and before the native call. The original hold still refused it.
  - Kit has the repeatable example for T2037. This was a private Files draft on one generated tmpfs volume with real Kit operations. The live system and removable drives remain with T2031.
- 2026-12-27T18:25Z done

## Result

On Linux arm64 tmpfs the native copy accepted the unchanged file. It refused both replacements under the same name, with the new occupant intact and the destination untouched.

All three holds ended on success and refusal. The final count of open files in the trial was zero. Kit has the example. The installed Files app and USB eject remain in T2031.
