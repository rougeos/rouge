---
id: T2227
title: Files — Prepare an isolated check of installed thumbnail storage
status: done
owner: apps-cache-scope
area: apps
created: 2026-12-27
updated: 2026-12-27T22:17Z
parent: T1735
---

## Goal

The fourteenth image contains desktop 42 with the Home cache from T2076. Prepare an offline example OS can review and run under a disposable test account folder. Check which installed entry can use a private cache and generated pictures without touching existing data.

Follow T2117 for scope. Keep the original account, desktop settings and cache untouched. Distinguish a second process from a full sign-out. OS controls the installed run.

## Done when

- [x] Identify the real installed reader, cache location and method of isolation. Cover an existing cache, a late failure and cleanup. If isolation is unavailable, document the missing support.
- [x] Provide a bounded reproducible rehearsal using only generated files. Show how to measure fresh and repeated reads, database and journal bytes and a changed original. Do not access the test PC or a live account.

## Log

- 2026-12-27T22:06Z started
- 2026-12-27T22:06Z OS agreed to review a self-contained example with generated pictures. Use only the trial folder for writes. Check the account cache before and after if launching Files. Keep the whole run under ten minutes and separate from a sign-out.
- 2026-12-27T22:08Z The image contains a single bundled Files entry. Its normal startup also opens saved window state and the session connection. I am isolating the thumbnail reader and its cache from both.
- 2026-12-27T22:10Z I checked the launcher and Files entry. The installed app bundles its code and also opens the window database and the session connection. Use the separate reader with matching source and installed dependencies.
  - Label those measurements separately from a real launch and a sign-out. Do not evaluate extracted code from a minified bundle.
- 2026-12-27T22:11Z Both desktop revisions use a dedicated thumbnails.sqlite under the app cache. The framework checks the explicit cache and data roots, their app identifier and ownership. The planned direct check uses matching reader source and installed dependencies. It does not launch Files or use a live session.
- 2026-12-27T22:13Z The offline rehearsal passed nine generated reader visits on each revision. Repeat hits opened and rechecked the original without decoding. Replacing it during a hit retired the old pixels. An injected cache error fell back to decoding, and loss of read access stopped before lookup. Local stand-ins supplied the Linux calls. Checking refusal and cleanup next.
- 2026-12-27T22:14Z Added controls for an unrecognized desktop, a shared or linked folder, a stale prior run, an incorrect cache and interruption after the first save. The local pressure guard deferred this second pass. Preparing the handoff while it recovers.
- 2026-12-27T22:15Z Normal pressure returned. Both rehearsals passed, with 8,192 bytes for the database after the first read and 12,288 after replacement. The normal post-close journal, WAL and SHM were empty. The 15-byte generated sidecar stayed intact and forced a fresh decode.
  - A second set of controls rejected unknown source, unsafe folders, a stale previous run and a foreign or linked cache. An interruption after the first save still removed the temporary tree. The synthetic account cache stayed unchanged.
- 2026-12-27T22:16Z checked: Identify the real installed reader, cache location and method of isolation. Cover an existing cache, a late failure and cleanup. If isolation is unavailable, document the missing support.
- 2026-12-27T22:16Z checked: Provide a bounded reproducible rehearsal using only generated files. Show how to measure fresh and repeated reads, database and journal bytes and a changed original. Do not access the test PC or a live account.
- 2026-12-27T22:16Z Five-file offline check ready for review for desktop 42 or 45. Nine separate readers share one generated cache. The outer limit including termination is 215 seconds. The account service stays untouched. OS has yet to run the reader with installed dependencies. A launch and full sign-out remain separate checks.
- 2026-12-27T22:17Z I checked both source pins, the installed binary and bundle locations, the private environment and the archive contents. The archive contains only the five reviewed files.
  - I repeated all nine visits for each revision with local substitutes. All six refusal or interruption controls passed and the synthetic account cache remained intact.
- 2026-12-27T22:17Z done

## Result

Prepared and independently rehearsed the isolated Files reader for desktop 42 and 45. Both revisions passed the nine visits with local substitutes. The installed check remains under T1735.
