---
id: T2045
title: Files' package: open a folder below an open one, without leaving the volume
status: queued
owner: t2037-held-items
area: kit
created: 2026-12-27
updated: 2026-12-27T12:10Z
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
