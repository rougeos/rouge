---
id: T1508
title: Image: four small cuts from the performance review
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-25T01:27Z
parent: T1342
---

## Goal

Four small cuts from the week's performance review, in one change so that they cost one build.

What each is worth is in os/docs/perf-review/2026-12-24.md. None of them unblocks anyone, so they ride along with a change that builds the image anyway.

## Done when

- [ ] The firmware updater looks for a newer catalogue once a day, not every hour, and still at the first start after a day off
- [ ] The Nvidia image does not carry the firmware of the driver it never loads (114 MB), and its other layers are still shared with the base image
- [ ] The account service's memory limit counts swap too, as every other unit of ours
- [ ] The printer database (127 MB) and the translations of programs that nobody sees are looked at: what needs them, and what of them can go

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
