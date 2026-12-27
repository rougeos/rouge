---
id: T2139
title: Files — Keep a disk folder open only while a reader needs it
status: done
owner: apps-files-version
area: apps
created: 2026-12-27
updated: 2026-12-27T17:07Z
parent: T2031
---

## Goal

Try Kit’s T2045 Folder.use and close with the Files directory reader from T2085. Work from a simulated opening and generated entries. Separate stopping new work from releasing the final handle.

Keep this private. No UI, mounts, real disks or personal folders.

## Done when

- [x] Repeat the late metadata read and same-name reconnect. Count which reader still owns the folder while it closes and after the final reply. Check another reader continues.
- [x] Give a repeatable small example. State whether the current reader can use the new interface, what needs to change and which checks require Linux.

## Log

- 2026-12-27T17:00Z started: Inspect Kit’s Folder.use and close and replay delayed size and date reads across simulated reconnects with a second reader.
- 2026-12-27T17:01Z The T2085 cache pins a Home path and later checks it by reopening the same path. An external reader needs a different entry point for both reads and stamp checks.
  - Kit aborts outstanding uses at close and waits for their callbacks. I will separate stopping a reader from the native handle being released.
- 2026-12-27T17:02Z Confirmed a close promise issue in Kit f1e8f0c36 using the real JavaScript wrapper with simulated Linux and native handles. Calling close from the abort listener without awaiting it gives a different promise that remains pending after the outer close completes. The native handle closed once.
  - Ordinary repeated closes matched. With two uses and one rejection, the handle stayed open until the last reply. Sent the reproducer to Apps for Kit.
- 2026-12-27T17:05Z Prepared a private reader change for the T2085 snapshot. Listing, watch registration, metadata and the stamp recheck now run inside Folder.use on children opened from the held root.
  - The generated cases pause open, readdir, lstat and native close separately. Normal memory pressure is required for the replay.
- 2026-12-27T17:06Z The delayed read passed for direct replacement and each of person, sign_out and shutdown. One old child remained after the root and watch closed, and after the reply until native close completed. The old observation stayed stopped.
  - The new opening retained 11 bytes and 100 seconds while the old 91 bytes and 900 seconds were dropped. The second reader kept its watch and changed from 32 to 64 bytes.
  - When openFolder or readdir was pending, cache preload resolved before the last release. Late opens closed without starting work and a late listing never retried the byte read. All native operations and deadlines were simulated.
- 2026-12-27T17:06Z checked: Repeat the late metadata read and same-name reconnect. Count which reader still owns the folder while it closes and after the final reply. Check another reader continues.
- 2026-12-27T17:06Z Coordinator replayed both versions. On 7c5b1fb85 both close calls return the same promise and it settles. Two overlapping reads still cause just one close after the last answer.
  - The four simulated retirement paths dropped the old result and left the other reader usable. The earlier cache completion cannot stand in for the last folder release.
- 2026-12-27T17:07Z Private replay and notes are in build/t2139. Run python3 -I -B -S build/t2139/replay.py for the original finding. Add --fixed 7c5b1fb85 for the correction. Both runs passed their expected outcomes here.
  - Files can use the interface with a verified root, scoped reads and stamp checks, and a count held from before opening until the last close. Preserve Home navigation rules and shared budgets.
  - Native Linux root identity, descriptor and watch behavior, link policy, blocked I/O and the one-second release target still need integration checks.
- 2026-12-27T17:07Z checked: Give a repeatable small example. State whether the current reader can use the new interface, what needs to change and which checks require Linux.
- 2026-12-27T17:07Z done

## Result

Kit’s proposed folder interface worked with the private Files reader. The watch stopped before the delayed read. Its last folder closed after that read. A new opening and a second reader stayed independent.

Replaying the fix in 7c5b1fb85 confirmed both close callers finished. Native handles and the eject deadline still need the Linux checks under T2031.
