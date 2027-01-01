---
id: T2625
title: Installer: our start-up keys beside Windows, with the maker's certificates kept
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T04:22Z
---

## Goal

With Windows on the same computer, the installer writes our start-up keys and keeps the certificates that are there, so that both systems start with Secure Boot on (D463).

Today it writes no keys beside another system, and a person has to leave Secure Boot off. The test of T1619 shows that both start once the keys are written this way.

The computer has to be put into setup mode by the person first. What the screen says there is part of this task.

## Log

- 2026-12-29T15:27Z started
- 2026-12-29T15:30Z started
- 2026-12-29T15:30Z Design: add our certificates beside those the firmware holds, never replace a list. Building on a work branch from the start-list branch.
- 2026-12-29T16:06Z Built on base/both-keys: the installer adds our certificates beside those the firmware holds, also with Windows on the computer. On virtual firmware the updates test passes, and a power cut before or after each write leaves both systems starting.
- 2026-12-29T16:22Z Built: the installer adds our certificates beside those the computer holds, also beside Windows, and removes none.
  - Tried with virtual firmware: both systems start. With the power cut between any two writes, both still start.
  - Where all keys were deleted beside Windows, it writes nothing and says why.
  - Before it lands: a check that Windows' own start-up program is covered by the computer's list, and both outside readings. Then image 30.
- 2026-12-29T16:53Z Windows' boot manager is now checked against the firmware's lists before any key is written, and faults found by two readings are repaired. Unit tests and check-sources pass; virtual firmware run next.
- 2026-12-29T17:18Z Virtual firmware runs pass: both systems start with Secure Boot on, and cuts among the key writes leave both starting. Real Microsoft-signed programs are judged right. Not tried on real firmware or with a real Windows.
- 2026-12-29T17:19Z Before any key is written, Windows' own start program must be accepted by the lists the computer holds. Both outside readings are judged and what was right in them is repaired; the runs on virtual firmware are green.
  - Decided by the coordinator: a disk with only data does not stop the keys if every start-up partition could be read; an emptied key exchange list does; the old lists are saved on the new installation before the first write.
  - Still open: a real Windows and real firmware.
- 2026-12-29T17:25Z Watch.protection_note is on base/both-keys, commit 9e5d0fe18b: windows_would_not_start, windows_keys_missing, not_written. No advice at the end of an installation.
- 2026-12-29T17:30Z The three points are on base/both-keys (d9e749815d), unit tests seen red then green. Trying them on virtual firmware on hosted runners.
- 2026-12-29T17:57Z Virtual firmware at d9e749815d: I21, the power cuts and new rows for the three points all passed. No real computer.
- 2026-12-29T17:59Z Read and in image 30's branch. The computer's key lists are saved on the new installation before the first write; a disk that only holds data no longer stops the keys; a missing key that Windows needs for its updates does.
  - The screens are told why keys were not written.
  - Left: a real computer with a real Windows, with a person beside it.
- 2026-12-29T21:36Z blocked: Built and read; in image 30, which goes out after image 29.
- 2026-12-30T04:22Z done

## Result

On main with image 30. The installer puts our start-up keys beside Windows' own, only where Windows would still start, and saves the computer's lists before the first write. Shown with virtual firmware and stand-ins for Windows; a real computer with Windows is still to be tried (T1619).
