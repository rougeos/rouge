---
id: T1182
title: Files — Try the folder copy with Kit’s real directory handle on disk
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:43Z
parent: T797
---

## Goal

Replay T1175 with the directory creation operation from T1164 on an isolated disk filesystem. Use generated data. Include the case where a completed folder is moved into an unread part of the source. Leave the naming and Stop choices in T1163 and T1170.

Check whether the new operation can also distinguish the directory Files just made from a different directory at that name when returning to New Folder in T1177.

## Done when

- [x] Verify the copy and refusal cases through real createFolder, identifyEntries and file copies. Check the contents and opened handles on completion and interruption. Record the tested filesystem and limits.
- [x] Check the same-name replacement after New Folder. Explain the behavior on a disk that gives no file identity. Keep the visible browser read-only and avoid any changes to Save.

## Log

- 2026-12-24T02:30Z started
- 2026-12-24T02:31Z Checking Kit’s Linux arm64 host and replaying the generated T1175 directory cases with real folder creation. Will compare the directory handle with a replacement at the same name for T1177.
- 2026-12-24T02:33Z Verified the supplied arm64 module and used Kit packages at b1cef7b7f. On private Btrfs and ext4 images the native operation created an open folder. On FAT, identity returned unavailable with fileSystem, creation returned unsupported and the directory stayed empty.
  - Each trial uses the shared Linux lock, a private mount and network namespace and an unprivileged test process. Generated homes go on the scratch disk only.
- 2026-12-24T02:36Z The native T1175 walk reproduced the closed-child case on Btrfs and ext4. The open-only control copied three files from two originals. Remembering every created folder stopped at z/injected after one copy.
  - Signed T1177 selected a replacement directory swapped in during refresh. Comparing the returned open folder with the parent’s entry instead produced unverified and no selection. The same editor correctly returned superseded after cancellation. FAT refused preparation before a write.
- 2026-12-24T02:37Z All 66 records matched on independent fresh images here. Btrfs and ext4 each ran 24 walk cases, seven New Folder cases and a direct moved-handle check. Two FAT cases refused without writing. No generated folder handles remained open.
  - A real post-creation permission failure returned unproven with EACCES. Only the otherItem response was simulated after a real creation. The original open handle still accepted a byte-FF child after a name swap, leaving the replacement empty.
  - After the last successful identity comparison another swap can still change what a name selects. Check as late as possible and revalidate later actions. This does not give a snapshot. No UI, Save, live queue or x86_64 verification.
- 2026-12-24T02:37Z checked: Verify the copy and refusal cases through real createFolder, identifyEntries and file copies. Check the contents and opened handles on completion and interruption. Record the tested filesystem and limits.
- 2026-12-24T02:37Z checked: Check the same-name replacement after New Folder. Explain the behavior on a disk that gives no file identity. Keep the visible browser read-only and avoid any changes to Save.
- 2026-12-24T02:37Z blocked: Awaiting Apps coordinator replay and review of the measured limits.
- 2026-12-24T02:41Z Btrfs matched the original 32 cases. All three local build slots were occupied and the ext4 replay timed out at 85 seconds before it reached disk setup.
  - Retrying with a longer wait for a slot. The disk check retains its 30 second limit.
- 2026-12-24T02:43Z unblocked
- 2026-12-24T02:43Z Coordinator replay matched every record on fresh Linux arm64 images. Btrfs and ext4 gave 32 cases each and FAT gave two. All three scratch images were removed.
  - The extended queue wait let ext4 and FAT complete. Future short replays can take one slot and keep the time limit per disk.
- 2026-12-24T02:43Z done

## Result

The real folder copy trial caught a finished child moved back into the source by keeping every created folder’s identity. Checking children again before leaving each folder caught the missing output. FAT refused before writing.

New Folder selected a replacement under the original name on both Btrfs and ext4. Comparing the still-open child after refresh caught the swap. T1187 covers the fix. The check cannot prevent later changes. The trial used generated trees on Linux arm64 and simulated only the otherItem response after a real creation.
