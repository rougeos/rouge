---
id: T138
title: Build run follow-ups: the freedesktop-sdk entry saved again when it grows, a retry for crate downloads, a waiting helper
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T05:46Z
---

## Goal

Three things left by the build-run work (T084) so that a run stays at about 40 minutes and does not fail for reasons that are not ours.

## Done when

- [ ] The entry holding every freedesktop-sdk artifact used is saved again when a run pulled something new (today it is saved once per pin, and later additions are pulled in every run)
- [ ] A crate download that fails is tried again before the build fails (run 50210484107 failed on one download in the graphics test client; the plugin returns nothing on a failed download)
- [ ] A waiting helper in os/tools that keeps the shared API rule (one call per pass, no sooner than every two minutes, a failed call means not known), and a page of OS CI notes that names it

## Log

- 2026-12-18T05:46Z started
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
