---
id: T2137
title: Dialogs for other apps: a choice on a USB stick is proven by held items
status: queued
owner: queued: t2037-held-items, after T2045
area: kit
created: 2026-12-27
updated: 2026-12-27T16:53Z
parent: T2031
---

## Goal

The Open and Save dialogs that Files shows for other apps compare each chosen item once more when the person confirms, so that another file under the same name is noticed.

On FAT and exFAT nothing on the disk proves which file it is. Today the choice goes on there: "cannot tell" is not "changed". A person who agreed to replace one file may so replace another that took its name a moment ago.

Since T2037 an app can hold items open while it asks, and a held item proves itself on such disks too. `pinChoice` runs in the same process as Files, so it can take held items beside the identities it takes now: for the folder and for each item.

Asked by Apps for the work on external disks (T2035, T935).

## Done when

- [ ] On a FAT and an exFAT volume a file that was replaced after the person selected it is told as changed at the confirmation, for Open and for Save over a file; seen red without it
- [ ] Without held items the answer is what it is today: where nothing proves the file, the choice goes on
- [ ] A volume that closes while the dialog is open is let go of, and the dialog says that the folder is gone
- [ ] The page about file dialogs and the package's README say how Files passes them
