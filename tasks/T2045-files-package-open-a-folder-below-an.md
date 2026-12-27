---
id: T2045
title: Files' package: open a folder below an open one, without leaving the volume
status: done
owner: t2037-held-items
area: kit
created: 2026-12-27
updated: 2026-12-27T18:41Z
parent: T2035
---

## Goal

Asked by Apps for external disks (T2031): Files proves once that the folder it opened is the disk that was meant. From then on everything has to start from that open folder: a listing, a choice, both ends of a copy, a retry.

The package's calls take open folders already. What is missing is the step between: from the disk's open folder to a folder inside it. By its full path a program can reach another disk that has come to the same place meanwhile.

After T2037, by the same agent: the same files change.

## Done when

- [x] From an open folder an app opens one below it by its path inside, and never one outside it or on another volume, also when a folder on the way is replaced or is a link that leads out
- [x] The answers tell apart: opened, missing, not a folder, leads outside, failed with the system's code
- [x] An app can list what is in an open folder without naming the folder's path again
- [x] Checked on btrfs, ext4, FAT and exFAT, with a volume that is replaced at the same path between two calls; each check seen red
- [x] The README says it with the example of an external disk, and Apps knows it

## Log

- 2026-12-27T15:14Z Sent the coordinator a short plan (openFolder by openat2 beneath and on the same mount; listing through the open folder's own path); waiting for their answer before code.
- 2026-12-27T15:20Z started
- 2026-12-27T15:23Z Built on kit/t2045-open-below (973ee94e9): openFolder, the folder's use and close, checks in Rust, Node and fs-volumes.sh. Not yet compiled. Waiting for hosted run gh-52129578353 until 20 minutes from now.
- 2026-12-27T15:28Z Compile run gh-52129578353: everything built; one Node test line called the Trash without its record, fixed. Started: kit run with macOS (volume checks), hosted runs for Node faults (gh-52130217170) and Rust faults (gh-52130233439). Waiting until 40 minutes from now.
- 2026-12-27T15:37Z Faults on hosted runners, each turned its check red: five in the open call (gh-52130233439), four in the folder's use and close (gh-52130715026, fs Node tests clean 89/0). NO_MAGICLINKS has no check of its own: BENEATH refuses those links by itself. Waiting for the kit run (volume checks, macOS).
- 2026-12-27T15:48Z Kit run 52130244824: macOS passed, volume checks 0 failed (143/0 on btrfs and ext4; a subvolume opens; a mount below is outside and a replaced disk is not opened from, on btrfs, ext4, FAT, exFAT). Unit red on the one test line since fixed. Old device names are taken by FAT and exFAT on Linux 7.0. Now pushed the first two volume faults; waiting for its unit job until 25 minutes from now.
- 2026-12-27T16:14Z First volume faults seen (run 52132713125): stick checks, the replaced-volume line and the mount below all red for their fault. Pushed the second set; waiting for its unit job until 25 minutes from now.
- 2026-12-27T16:30Z The second set of faults did not compile (a mistake in the fault). Pushed again; waiting until 25 minutes from now.
- 2026-12-27T16:58Z Second volume faults seen (run 52137986185): a subvolume taken as outside, a failed second step not undone, a folder opened from its path, each red. Reverted; main merged (T2037 landed there, so its files conflicted). Waiting for the clean kit run on the merged head, until 45 minutes from now.
- 2026-12-27T17:05Z Apps found that a close called from a use's abort signal gave a second promise that never ended. Fixed and a check added; pushed [skip ci] and running it on a hosted runner (gh-52142294440), until 15 minutes from now. The clean kit run on f1e8f0c36 goes on meanwhile; the head with the fix needs its own.
- 2026-12-27T17:09Z Hosted run gh-52142294440: 90 pass, 1 file-level failure from my own test ending its use twice. Fixed (9926cab1c), pushed: a new kit run replaces the one on f1e8f0c36. Faults on gh-52142709397. Waiting until 45 minutes from now.
- 2026-12-27T17:14Z gh-52142709397: fs Node tests 90/0; five faults in the folder's use and close each turned their check red. Waiting for the kit run on 9926cab1c.
- 2026-12-27T17:17Z checked: From an open folder an app opens one below it by its path inside, and never one outside it or on another volume, also when a folder on the way is replaced or is a link that leads out
- 2026-12-27T17:17Z checked: The answers tell apart: opened, missing, not a folder, leads outside, failed with the system's code
- 2026-12-27T17:17Z checked: An app can list what is in an open folder without naming the folder's path again
- 2026-12-27T17:17Z checked: Checked on btrfs, ext4, FAT and exFAT, with a volume that is replaced at the same path between two calls; each check seen red
- 2026-12-27T17:17Z checked: The README says it with the example of an external disk, and Apps knows it
- 2026-12-27T18:41Z done

## Result

On main with 993d12960. openFolder opens a folder below an open one and never leaves the disk; checked on btrfs, ext4, FAT and exFAT. The whole run 52149312574 was read job by job on both processor types and macOS.
