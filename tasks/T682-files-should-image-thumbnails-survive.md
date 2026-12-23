---
id: T682
title: Files — Should image thumbnails survive sign-out?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T07:37Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T524
---

## Goal

D507 places thumbnails inside Files’ own storage. Decide how long they should last and whether they belong in file history and backups.

The Files window and its selection are saved separately. Their restoration does not depend on thumbnails.

## Choice

After signing out and back in, should thumbnails appear from a saved cache or be generated again?

I recommend keeping a small cache inside Files across sign-outs, excluded from history and backups. Until OS supports that exclusion, keep thumbnails in memory. Otherwise a deleted photo could leave a small copy in older backups.

At 2×, 10,000 sample thumbnails would take about 27 MiB before indexing. We can try a 32 MiB limit. Files would check that the original is still accessible and unchanged before showing a cached image.

1. Keep thumbnails across sign-outs. Exclude them from history and backups.
2. Rebuild on each sign-in. Keep thumbnails in memory only.
3. Keep them with the other Files data, including in history and backups.

Lean: 1

## Done when

- [ ] Record the owner’s retention choice in the Files and backup designs. Tell OS and Kit what the decision requires.
- [ ] Give T524 a measurable cache limit to try and define what happens on source replacement, deletion and lost access.

## Log

- 2026-12-23T07:37Z started
- 2026-12-23T07:37Z T524 measured 14,080 bytes for five sample thumbnails at 2×. Repeating that mix for 10,000 images takes about 27 MiB before indexes. Square images would use 39 MiB. A 32 MiB disk cap is a candidate to measure.
  - The account service excludes the general cache and Flatpak folders from history. Files app storage has no equivalent exclusion today. Eviction would leave older copies in snapshots.
- 2026-12-23T07:37Z asked: After signing out and back in, should thumbnails appear from a saved cache or be generated again? I recommend keeping a small cache inside Files across sign-outs, excluded from history and backups. Until OS supports that exclusion, keep thumbnails in memory. Otherwise a deleted photo could leave a small copy in older backups. At 2×, 10,000 sample thumbnails would take about 27 MiB before indexing. We can try a 32 MiB limit. Files would check that the original is still accessible and unchanged before showing a cached image. (1: Keep thumbnails across sign-outs. Exclude them from history and backups.; 2: Rebuild on each sign-in. Keep thumbnails in memory only.; 3: Keep them with the other Files data, including in history and backups.)
