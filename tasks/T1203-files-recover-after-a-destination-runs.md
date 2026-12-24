---
id: T1203
title: Files — Recover after a destination runs out of space
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:37Z
parent: T797
---

## Goal

T617 can restore room in a full account after Files has already reported an error. Check what happens to a copy, a move and Trash if the destination runs out of room before commit.

Use an isolated generated volume with a small explicit limit. Protect real storage and avoid changes to the design.

## Done when

- [x] Drive the real Files and Kit operations on a bounded Linux fixture. Record what remains of the source, the requested destination, any partial data and any Trash record. Distinguish a same-volume rename from an unsupported move.
- [x] Restore space. Check for unsolicited writes and try a fresh explicit request. Keep unrelated jobs, saved content and the names a person selected intact. Report the result and provide a replay.

## Log

- 2026-12-24T03:31Z started
- 2026-12-24T03:32Z At 01c95b262 Files removes a failed copy’s progress from completed bytes. Kit polls every 100 ms and gives no final progress callback on failure, so a short refusal may show no progress. I will record the public queue and compare with the native counter on a second pass. All pressure stays inside explicit tmpfs limits in a private mount namespace.
- 2026-12-24T03:34Z The first real arm64 replay passed. An isolated 12 MiB tmpfs with 2.5 MiB free refused a 4 MiB copy as noSpace on the destination. All 2.5 MiB were free again afterward and there was no partial name. An empty file and an unrelated job completed. The existing literal name remained a conflict.
  - At zero free bytes a same-mount rename completed and was confirmed. Another mount returned otherVolume without copying. Trash returned failed with ENOSPC, kept the original and left neither metadata nor payload.
- 2026-12-24T03:34Z checked: Drive the real Files and Kit operations on a bounded Linux fixture. Record what remains of the source, the requested destination, any partial data and any Trash record. Distinguish a same-volume rename from an unsupported move.
- 2026-12-24T03:34Z Repeated with the second mount as the source of the refused cross-volume move, so both moves targeted a full folder. The public queue went straight from discovering to failed with zero credited bytes for both failed copies. Reading the real native counter separately showed 1 MiB counted before the 4 MiB copy failed. It measures completed chunks, not every transient write. No copy progress callback was fabricated.
- 2026-12-24T03:35Z After releasing the two generated pressure files, seven jobs, their attempts, the destination names, 8,364,032 free bytes and the empty Trash stayed unchanged for 300 ms. Explicit Retry copied the exact 4 MiB byte-named source. Retry refused a replaced source as otherItem. Choosing it afresh succeeded. A new Trash request yielded exactly one verified payload and record.
  - Both bounded replays passed. Run bash build/t1203/replay plain and bash build/t1203/replay observe. This was tmpfs data space, not Btrfs quota, actual T617 growth, metadata exhaustion or a failure at flush.
- 2026-12-24T03:35Z checked: Restore space. Check for unsolicited writes and try a fresh explicit request. Keep unrelated jobs, saved content and the names a person selected intact. Report the result and provide a replay.
- 2026-12-24T03:35Z blocked: Waiting for Apps review of the isolated Linux results. No product patch is pending.
- 2026-12-24T03:37Z Replayed both arm64 runs independently on 01c95b262. The copy reported 1 MiB written internally before failure. All temporary space was recovered and Files credited zero bytes. A distinct name with the same visible text remained in conflict.
  - At zero free space a rename still worked. Trash kept the source when the record could not be written. After space returned the jobs stayed still. The requested Retry copied the original and refused a replacement.
- 2026-12-24T03:37Z done

## Result

Both bounded Linux trials passed. A failed copy recovered all temporary space, and a failed Trash operation left neither a payload nor a record. Unrelated jobs completed. An explicit Retry used the original byte name and refused a replaced source.

This was a generated tmpfs volume. Account growth, Btrfs quotas and errors during a later flush are separate checks.
