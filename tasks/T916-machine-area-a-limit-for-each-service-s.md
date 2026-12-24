---
id: T916
title: Machine area: a limit for each service's folder
status: in-progress
owner: t916-limits
area: os
created: 2026-12-23
updated: 2026-12-24T08:25Z
---

## Goal

No service can use up the machine area and crowd out the accounts' files.

The machine area is 128 MiB, encrypted, and shared: the accounts, the crash records, the paired Bluetooth devices, and soon the networks and the computer's own settings (T863, T896, T897) each keep a folder there. Nothing limits a folder today.

A limit of the file system's own for each folder, set where the area is opened, would hold for every service at once. systemd's own limit for a service's folder is not applied on btrfs.

## Done when

- [ ] Each service's folder in the area has a limit, and the accounts' folder has room that no other can take
- [ ] A test fills one folder to its limit, and an account is made and changed beside it
- [ ] An area made by an earlier image gets the limits at its next start, with nothing lost

## Log

- 2026-12-24T08:25Z assigned: t916-limits
- 2026-12-24T08:25Z started
