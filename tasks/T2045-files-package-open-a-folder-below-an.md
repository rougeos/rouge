---
id: T2045
title: Files' package: open a folder below an open one, without leaving the volume
status: in-progress
owner: t2037-held-items
area: kit
created: 2026-12-27
updated: 2026-12-27T16:30Z
parent: T2035
---

## Goal

Asked by Apps for external disks (T2031): Files proves once that the folder it opened is the disk that was meant. From then on everything has to start from that open folder: a listing, a choice, both ends of a copy, a retry.

The package's calls take open folders already. What is missing is the step between: from the disk's open folder to a folder inside it. By its full path a program can reach another disk that has come to the same place meanwhile.

After T2037, by the same agent: the same files change.

## Done when

- [ ] From an open folder an app opens one below it by its path inside, and never one outside it or on another volume, also when a folder on the way is replaced or is a link that leads out
- [ ] The answers tell apart: opened, missing, not a folder, leads outside, failed with the system's code
- [ ] An app can list what is in an open folder without naming the folder's path again
- [ ] Checked on btrfs, ext4, FAT and exFAT, with a volume that is replaced at the same path between two calls; each check seen red
- [ ] The README says it with the example of an external disk, and Apps knows it

## Log

- 2026-12-27T15:14Z Sent the coordinator a short plan (openFolder by openat2 beneath and on the same mount; listing through the open folder's own path); waiting for their answer before code.
- 2026-12-27T15:20Z started
- 2026-12-27T15:23Z Built on kit/t2045-open-below (973ee94e9): openFolder, the folder's use and close, checks in Rust, Node and fs-volumes.sh. Not yet compiled. Waiting for hosted run gh-52129578353 until 20 minutes from now.
- 2026-12-27T15:28Z Compile run gh-52129578353: everything built; one Node test line called the Trash without its record, fixed. Started: kit run with macOS (volume checks), hosted runs for Node faults (gh-52130217170) and Rust faults (gh-52130233439). Waiting until 40 minutes from now.
- 2026-12-27T15:37Z Faults on hosted runners, each turned its check red: five in the open call (gh-52130233439), four in the folder's use and close (gh-52130715026, fs Node tests clean 89/0). NO_MAGICLINKS has no check of its own: BENEATH refuses those links by itself. Waiting for the kit run (volume checks, macOS).
- 2026-12-27T15:48Z Kit run 52130244824: macOS passed, volume checks 0 failed (143/0 on btrfs and ext4; a subvolume opens; a mount below is outside and a replaced disk is not opened from, on btrfs, ext4, FAT, exFAT). Unit red on the one test line since fixed. Old device names are taken by FAT and exFAT on Linux 7.0. Now pushed the first two volume faults; waiting for its unit job until 25 minutes from now.
- 2026-12-27T16:14Z First volume faults seen (run 52132713125): stick checks, the replaced-volume line and the mount below all red for their fault. Pushed the second set; waiting for its unit job until 25 minutes from now.
- 2026-12-27T16:30Z The second set of faults did not compile (a mistake in the fault). Pushed again; waiting until 25 minutes from now.
