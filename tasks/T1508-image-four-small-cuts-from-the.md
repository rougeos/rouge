---
id: T1508
title: Image: four small cuts from the performance review
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-25T08:02Z
parent: T1342
---

## Goal

Four small cuts from the week's performance review, in one change so that they cost one build.

What each is worth is in os/docs/perf-review/2026-12-24.md. None of them unblocks anyone, so they ride along with a change that builds the image anyway.

## Done when

- [x] The firmware updater looks for a newer catalogue once a day, not every hour, and still at the first start after a day off
- [x] The Nvidia image does not carry the firmware of the driver it never loads (114 MB), and its other layers are still shared with the base image
- [x] The account service's memory limit counts swap too, as every other unit of ours
- [x] The printer database (127 MB) and the translations of programs that nobody sees are looked at: what needs them, and what of them can go

## Log

- 2026-12-24T23:51Z started
- 2026-12-24T23:51Z First three items committed locally on base/desktop-pin14 (not built): a drop-in for fwupd-refresh.timer (daily and 15 min after each start, the catalogue being in memory); rouge-nvidia leaves out linux-firmware's nvidia/ (its own 114.7 MB layer in today's images, so the other layers stay shared; the download goes from 1.47 GB to about 1.36 GB, an estimate: those files are compressed already); MemorySwapMax=0 for rouge-accounts.service.
  - Item 4, a look only. The printer database is foomatic-db (107 MB layer), pulled in by freedesktop-sdk's cups-daemon; only setting up older printers needs it, and nothing of ours sets up a printer yet.
  - /usr/share/locale is not only translations: at least 200 MB of it is dictionaries.bst's spelling and thesaurus files, which we use; the rest is programs' messages, which a localized system needs.
- 2026-12-24T23:53Z Items 1 to 3 are ready on the same branch and read by the coordinator; item 4 was a look only.
  - The firmware updater looks 15 minutes after a start and then daily, each with up to an hour of random delay. It cannot remember its last look, since /var is new at every start.
  - The Nvidia image leaves that firmware out, and its build now fails if it comes back. It is a layer of its own, so the others should stay shared: to be read from the run.
- 2026-12-25T00:10Z base/desktop-pin14 merged origin/main (ab7a8fe60) and is pushed at 91840365d, once, with no job word; one full run, 51691765923, is in progress.
- 2026-12-25T01:27Z Run 51691765923 is green. rouge-nvidia's download is 1,355,478,891 bytes (zstd), 113,971,220 less than main's 1,469,450,111; 97 layers, 3,844,311,642 bytes uncompressed (main: 98 and 3,958,980,079).
  - Compared by digest: it shares 87 of rouge's 94 layers (3,443,763,200 bytes).
  - The 7 not shared are nouveau's firmware (114,667,520, left out on purpose) and 6 small layers (5.9 MB) into which NVIDIA's own files are packed beside rouge's, or which hold files that differ by variant (os-release, modules.*, ld.so.cache).
- 2026-12-25T01:29Z checked: The account service's memory limit counts swap too, as every other unit of ours
- 2026-12-25T01:53Z Item 2, the layers before and after, compared by digest.
  - Before (main's run 51691488671): rouge-nvidia shared 88 of rouge's 94 layers. The six it did not share were small ones, 5.9 MB, into which NVIDIA's files or variant files are packed.
  - After (run 51691765923): 87 of 94 shared. The same six differ, and the seventh is nouveau's firmware, left out on purpose.
  - So no layer stopped being shared except the one removed.
- 2026-12-25T01:53Z checked: The Nvidia image does not carry the firmware of the driver it never loads (114 MB), and its other layers are still shared with the base image
- 2026-12-25T02:14Z Item 1, read in a VM of run 51691765923's aarch64 test image (mac-vm).
  - The timer's calendar is daily, and it has OnBootSec=15min; the hourly line is gone. /var is tmpfs.
  - First start at 01:57:24: the timer fired at 02:13:40 (15 min and a random delay), downloaded the catalogue and succeeded; the next time was then 00:38 the following day.
  - Second start at about 02:14: no last trigger, the next in 26 min. So every start looks, however long the computer was off.
  - No automatic check in the run reads this.
- 2026-12-25T02:14Z checked: The firmware updater looks for a newer catalogue once a day, not every hour, and still at the first start after a day off
- 2026-12-25T08:02Z Looked at, and both stay for now.
  - The printer database (107 MB) comes with the print service and is needed only by old printers. Whether and how the product prints is open (Q157); the database is decided with it.
  - /usr/share/locale: at least 200 MB of it are dictionaries that apps use. The translations of programs nobody sees are the small rest, not worth an element of our own.
- 2026-12-25T08:02Z checked: The printer database (127 MB) and the translations of programs that nobody sees are looked at: what needs them, and what of them can go
- 2026-12-25T08:02Z done

## Result

The Nvidia image is 114 MB smaller, the firmware updater asks once a day, and the account service's memory limit counts swap. The printer database stays until printing is decided (Q157).
