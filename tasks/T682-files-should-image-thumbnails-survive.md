---
id: T682
title: Files — Should image thumbnails survive sign-out?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T11:17Z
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

## Answer

- 2026-12-23T11:11Z option 1: Keep thumbnails across sign-outs. Exclude them from history and backups.; Each app will have a folder like: ~/apps/com.rougeos.Files/ In that folder, we'll have a determined structure: /data /cache /tmp These folders will be exposes to app and be set as the correct XDG variables. The builtin backup tool will automatically skip folders like cache/tmp.

## Done when

- [x] Record the owner’s retention choice in the Files and backup designs. Tell OS and Kit what the decision requires.
- [x] Give T524 a measurable cache limit to try and define what happens on source replacement, deletion and lost access.

## Log

- 2026-12-23T07:37Z started
- 2026-12-23T07:37Z T524 measured 14,080 bytes for five sample thumbnails at 2×. Repeating that mix for 10,000 images takes about 27 MiB before indexes. Square images would use 39 MiB. A 32 MiB disk cap is a candidate to measure.
  - The account service excludes the general cache and Flatpak folders from history. Files app storage has no equivalent exclusion today. Eviction would leave older copies in snapshots.
- 2026-12-23T07:37Z asked: After signing out and back in, should thumbnails appear from a saved cache or be generated again? I recommend keeping a small cache inside Files across sign-outs, excluded from history and backups. Until OS supports that exclusion, keep thumbnails in memory. Otherwise a deleted photo could leave a small copy in older backups. At 2×, 10,000 sample thumbnails would take about 27 MiB before indexing. We can try a 32 MiB limit. Files would check that the original is still accessible and unchanged before showing a cached image. (1: Keep thumbnails across sign-outs. Exclude them from history and backups.; 2: Rebuild on each sign-in. Keep thumbnails in memory only.; 3: Keep them with the other Files data, including in history and backups.)
- 2026-12-23T11:11Z answered: option 1 (Keep thumbnails across sign-outs. Exclude them from history and backups.); Each app will have a folder like: ~/apps/com.rougeos.Files/ In that folder, we'll have a determined structure: /data /cache /tmp These folders will be exposes to app and be set as the correct XDG variables. The builtin backup tool will automatically skip folders like cache/tmp.
- 2026-12-23T11:12Z Received the answer on the Apps board. Recording D513 for the app data, cache and temporary folders and for thumbnail retention. Coordinating history and backup exclusions with OS and app directory discovery with Kit.
- 2026-12-23T11:16Z OS acknowledged the platform scope in #5119 and started T756. Kit assigned T757. The platform will supply app locations, so Files will not construct cache paths from an app ID.
  - The current image exposes a shared session cache. Keep real thumbnails in memory until the app-specific cache and exclusions are available. History and backup are planned, so their end-to-end checks remain outstanding.
- 2026-12-23T11:16Z D513 specifies retention and the app directory layout. Specs 16 and 20 describe Files and backup behavior. T758 is testing the 32 MiB trial with generated images, including eviction, source changes and loss of access.
- 2026-12-23T11:16Z checked: Record the owner’s retention choice in the Files and backup designs. Tell OS and Kit what the decision requires.
- 2026-12-23T11:16Z checked: Give T524 a measurable cache limit to try and define what happens on source replacement, deletion and lost access.
- 2026-12-23T11:17Z done

## Result

D513 landed in da5cea3f2. Files keeps thumbnails across sign-outs in its own cache. History and backups skip app cache and temporary folders. OS accepted T756 and Kit accepted T757. T758 is measuring a possible limit on generated data. Real thumbnails stay in memory until OS and Kit provide the excluded location.
