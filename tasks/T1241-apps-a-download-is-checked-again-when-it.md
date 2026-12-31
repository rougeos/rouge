---
id: T1241
title: Apps: a download is checked again when it is taken over
status: in-progress
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-30T00:28Z
parent: T516
---

## Goal

The first half of an install downloads into a repository of its own, and the second half takes the download over and checks it once more. Flatpak works this way itself when it installs for the whole machine.

Then each half checks what it is given, and neither has to take the other's word.

It comes after the App Store can install (T516, stage C). First a short page: what Flatpak's and ostree's libraries offer for it, and what it costs in time and disk.

## Done when

- [x] A page says what the libraries offer and what an install and an update cost beside today's
- [ ] The first half writes in no folder of an installed app or of the account's repository
- [ ] The second half checks the signature and each file, and a changed file is refused in a test

## Log

- 2026-12-24T05:29Z T516's agent wrote a page on how to do it, and the coordinator accepts its direction: a small patch to our own Flatpak, which makes its two functions for a download apart and its taking over usable for an account.
  - Measured: taking over 600 MB takes 1.8 s and no extra disk, because the files are linked and not copied. So the second half begins only when nothing of the first runs any more.
  - Not tried yet: x86_64, and a download by differences.
- 2026-12-30T00:11Z started
- 2026-12-30T00:28Z Measured with ostree alone on x86_64 and arm64: a download into its own repository takes differences (static deltas) as today's does, and taking over 600 MB takes about 1 s and 1 MB of disk.
- 2026-12-30T00:28Z A page with the plan, os/docs/apps-download.md, is committed on the work branch and waits for the coordinator's reading. No change to the service. Flatpak itself was not measured.
- 2026-12-30T00:28Z checked: A page says what the libraries offer and what an install and an update cost beside today's
- 2026-12-30T00:28Z The page is written and accepted: a download would go into a repository of its own, and a step without the network would check every file as it takes it over.
  - It costs about one second for 600 MB and no extra disk, measured with ostree alone on both processors. Downloads by differences keep working.
  - It needs a small patch to our Flatpak and one more unit.
  - To be built later, but before anyone but the owner uses the store.
