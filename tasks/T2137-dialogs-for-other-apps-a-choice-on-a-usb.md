---
id: T2137
title: Dialogs for other apps: a choice on a USB stick is proven by held items
status: in-progress
owner: queued: t2037-held-items, after T2045
area: kit
created: 2026-12-27
updated: 2026-12-27T18:29Z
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

## Log

- 2026-12-27T17:17Z started
- 2026-12-27T17:17Z Sent the coordinator the plan; waiting for their yes before code.
- 2026-12-27T17:30Z Built on kit/t2137-held-choice (4888283ee, from the joint tree of the forty-third). Waiting for hosted job gh-52145443807 (compile, tests, six faults), expected by 17:55Z; then a full kit run for the FAT and exFAT checks.
- 2026-12-27T17:54Z Hosted gh-52146636723: compile, clippy (with -A clippy::clone-on-copy, a lint of the joint tree in backend-rune that is not ours, told to the coordinator), typecheck, core tests, 24/24 dialog tests; 5 faults caught, one did not compile and is run again (gh-52148243577). Full kit run on 61eda9484 with macOS is under way, expected by 18:44Z.
- 2026-12-27T17:55Z The empty commit started no run: the full run is 52148397818 (dispatched, with macOS), on 61eda9484f.
- 2026-12-27T18:29Z Full run 52148397818: macOS passed, FAT and exFAT volume checks 0 failed; red in debug check (the known lint), unit and behaviour 2 and 6 on checks of other parts. Now a run with the held comparison taken out, to see the FAT check red; expected by 18:59Z.
- 2026-12-27T18:29Z Read whole and accepted at 4888283ee; joined to the tree of the forty-fourth version. The red parts of run 52148397818 belong to other pieces of the old joint tree. Open: the FAT and exFAT check seen red with the comparison taken out.
