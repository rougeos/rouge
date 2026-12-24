---
id: T1336
title: Files — Recheck thumbnail storage with both installed app identities
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:20Z
parent: T524
---

## Goal

The OS now provides separate cache folders for the image and trial apps (T756). Replay thumbnail reuse with the real Kit appFolders mapping, the two launcher environments in T1238 and generated app homes. Check the older T758 and T934 assumptions against the current source.

D507 puts thumbnails in the app cache. Keep retention and size open in T939. Work only in private scratch on generated inputs. No user images, installed VM, permanent cache, design or product changes.

## Done when

- [ ] Compare cold and warm use, a source replacement, a missing or unusable cache, separate application identities and a deleted cache after restart. Check that nothing falls back to the database, general cache or another app’s directory.
- [ ] Identify the smallest production integration that does not depend on a retention decision. Supply a repeatable test and the limits of what it covers. Keep an actual installed check separate.

## Log

- 2026-12-24T08:20Z started
